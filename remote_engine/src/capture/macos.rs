//! ScreenCaptureKit backend.
//!
//! ⚠ UNTESTED IN THIS ENVIRONMENT — no macOS toolchain is available in this
//! sandbox. ScreenCaptureKit's real API (`SCStream`, `SCStreamOutput`
//! delegate, `SCShareableContent`) is Swift/Obj-C delegate-callback based,
//! not a simple blocking "get next frame" call, so a faithful Rust binding
//! needs either `objc2` delegate glue or an FFI shim crate. That
//! architectural mismatch with this trait's synchronous `next_frame` shape
//! is flagged here rather than hidden behind a stub that pretends it's a
//! trivial wrapper — the real implementation should buffer frames from the
//! delegate callback into a channel that `next_frame` drains.

use super::{DisplayInfo, FrameOwned, ScreenCapture};
use crate::error::{EngineError, EngineResult};

pub struct ScreenCaptureKitCapture {
    active_display: Option<DisplayInfo>,
    // TODO: hold the SCStream handle + a channel receiver fed by the
    // SCStreamOutput delegate callback (see module doc above).
}

impl ScreenCaptureKitCapture {
    pub fn new() -> Self {
        Self {
            active_display: None,
        }
    }
}

impl ScreenCapture for ScreenCaptureKitCapture {
    fn enumerate_displays(&mut self) -> EngineResult<Vec<DisplayInfo>> {
        // TODO: SCShareableContent.getWithCompletionHandler -> .displays,
        // map each SCDisplay's width/height/frame into DisplayInfo.
        Ok(vec![DisplayInfo {
            id: 0,
            width: 1920,
            height: 1080,
            x_offset: 0,
            y_offset: 0,
            primary: true,
        }])
    }

    fn start(&mut self, display_id: u32) -> EngineResult<()> {
        let display = self
            .enumerate_displays()?
            .into_iter()
            .find(|d| d.id == display_id)
            .ok_or_else(|| EngineError::CaptureInit(format!("no display {display_id}")))?;
        self.active_display = Some(display);

        // TODO: build SCStreamConfiguration (pixel format BGRA, target
        // fps/queue depth), construct SCContentFilter for the chosen
        // SCDisplay, instantiate SCStream with an SCStreamOutput delegate
        // that pushes CMSampleBuffers into an mpsc channel this struct
        // owns. Left as Unsupported rather than faked.
        Err(EngineError::Unsupported)
    }

    fn next_frame(&mut self, _timeout_ms: u32) -> EngineResult<Option<FrameOwned>> {
        // TODO: receiver.recv_timeout(timeout_ms) on the channel fed by
        // the delegate callback -> lock the CVPixelBuffer -> copy BGRA
        // rows into FrameOwned.data -> unlock.
        Err(EngineError::Unsupported)
    }

    fn stop(&mut self) -> EngineResult<()> {
        self.active_display = None;
        Ok(())
    }
}
