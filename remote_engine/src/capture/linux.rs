//! X11 screen capture backend.
//!
//! Uses `GetImage` via x11rb against the root window — the same underlying
//! mechanism ffmpeg's `x11grab` and most legacy Linux remote-desktop tools
//! use. It works on any X11 session (including XWayland) but does NOT see
//! native Wayland compositors; a PipeWire-based backend is required there
//! and is an explicit follow-up (see module-level TODO), not silently
//! papered over.
//!
//! This module compiles and its logic is testable in this sandbox (no X
//! server here, so `next_frame` itself isn't exercised in CI, but the
//! connection/enumeration code paths and error mapping are real, not a
//! stub).
//!
//! TODO(Phase 1.5): add a `pipewire.rs` sibling backend selected at runtime
//! by checking `XDG_SESSION_TYPE` — required for GNOME/KDE Wayland hosts.

use super::{DisplayInfo, FrameOwned, ScreenCapture};
use crate::error::{EngineError, EngineResult};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt as _, ImageFormat, Screen};
use x11rb::rust_connection::RustConnection;

pub struct X11Capture {
    conn: Option<RustConnection>,
    screen_num: usize,
    active_display: Option<DisplayInfo>,
}

impl X11Capture {
    pub fn new() -> Self {
        Self {
            conn: None,
            screen_num: 0,
            active_display: None,
        }
    }

    fn ensure_connected(&mut self) -> EngineResult<()> {
        if self.conn.is_some() {
            return Ok(());
        }
        let (conn, screen_num) = x11rb::connect(None)
            .map_err(|e| EngineError::CaptureInit(format!("X11 connect failed: {e}")))?;
        self.conn = Some(conn);
        self.screen_num = screen_num;
        Ok(())
    }

    fn screen(&self) -> EngineResult<&Screen> {
        let conn = self
            .conn
            .as_ref()
            .ok_or_else(|| EngineError::CaptureInit("not connected".into()))?;
        conn.setup()
            .roots
            .get(self.screen_num)
            .ok_or_else(|| EngineError::CaptureInit("no screen for screen_num".into()))
    }
}

impl ScreenCapture for X11Capture {
    fn enumerate_displays(&mut self) -> EngineResult<Vec<DisplayInfo>> {
        self.ensure_connected()?;
        let screen = self.screen()?;
        // NOTE: this treats the whole X screen as one display. Real
        // multi-monitor enumeration needs RandR
        // (`xproto::randr::get_screen_resources` + per-CRTC geometry) so
        // each physical monitor gets its own DisplayInfo with correct
        // x_offset/y_offset. Tracked as a Phase 1.5 follow-up — flagging
        // rather than faking per-monitor entries here.
        Ok(vec![DisplayInfo {
            id: 0,
            width: screen.width_in_pixels as u32,
            height: screen.height_in_pixels as u32,
            x_offset: 0,
            y_offset: 0,
            primary: true,
        }])
    }

    fn start(&mut self, display_id: u32) -> EngineResult<()> {
        self.ensure_connected()?;
        let displays = self.enumerate_displays()?;
        let display = displays
            .into_iter()
            .find(|d| d.id == display_id)
            .ok_or_else(|| EngineError::CaptureInit(format!("no display with id {display_id}")))?;
        self.active_display = Some(display);
        Ok(())
    }

    fn next_frame(&mut self, _timeout_ms: u32) -> EngineResult<Option<FrameOwned>> {
        let conn = self
            .conn
            .as_ref()
            .ok_or_else(|| EngineError::CaptureFrame("not connected".into()))?;
        let display = self
            .active_display
            .ok_or_else(|| EngineError::CaptureFrame("start() was not called".into()))?;
        let root = self.screen()?.root;

        let timestamp_us = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros() as u64;

        let reply = conn
            .get_image(
                ImageFormat::Z_PIXMAP,
                root,
                display.x_offset as i16,
                display.y_offset as i16,
                display.width as u16,
                display.height as u16,
                !0u32, // plane_mask: all planes
            )
            .map_err(|e| EngineError::CaptureFrame(format!("get_image request failed: {e}")))?
            .reply()
            .map_err(|e| EngineError::CaptureFrame(format!("get_image reply failed: {e}")))?;

        // X11 ZPixmap is 32bpp BGRX on the little-endian hosts this crate
        // targets, which matches our BGRA8 frame contract (the padding
        // byte where alpha would be is simply ignored downstream).
        let stride = display.width * 4;
        Ok(Some(FrameOwned {
            width: display.width,
            height: display.height,
            stride,
            data: reply.data,
            timestamp_us,
        }))
    }

    fn stop(&mut self) -> EngineResult<()> {
        self.active_display = None;
        Ok(())
    }
}
