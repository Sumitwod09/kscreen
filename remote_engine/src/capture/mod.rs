//! Cross-platform screen capture abstraction.
//!
//! Each OS backend implements [`ScreenCapture`] and produces raw frames on
//! demand. Capture typically runs at 60-144Hz on the hot path, so backends
//! should avoid unnecessary per-frame heap churn where the native API
//! allows it (Phase 2's encoder pass is where these bytes get expensive —
//! keep this layer as cheap as possible).

use crate::error::EngineResult;

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

/// Describes one physical/virtual display the host can capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayInfo {
    pub id: u32,
    pub width: u32,
    pub height: u32,
    pub x_offset: i32,
    pub y_offset: i32,
    pub primary: bool,
}

/// A captured frame, normalized to tightly-packed BGRA8 regardless of the
/// backend's native surface format. This matches DXGI's native format
/// directly (zero-copy on Windows) and is a cheap fixed-cost remap on
/// X11/ScreenCaptureKit, and is what the Phase 2 VP8/H264 encoder expects
/// as input.
pub struct FrameOwned {
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub data: Vec<u8>,
    pub timestamp_us: u64,
}

/// Platform screen capture backend contract.
pub trait ScreenCapture {
    /// List displays available to capture on this host.
    fn enumerate_displays(&mut self) -> EngineResult<Vec<DisplayInfo>>;

    /// Begin capturing the given display. Implementations must tear down
    /// any previous session before starting a new one.
    fn start(&mut self, display_id: u32) -> EngineResult<()>;

    /// Fetch the next frame, waiting up to `timeout_ms`. Returns `Ok(None)`
    /// on timeout (e.g. DXGI's dirty-region model can legitimately have no
    /// new frame ready) so the caller can service session teardown or
    /// heartbeat work without blocking indefinitely.
    fn next_frame(&mut self, timeout_ms: u32) -> EngineResult<Option<FrameOwned>>;

    /// Stop capture and release backend resources.
    fn stop(&mut self) -> EngineResult<()>;
}

/// Construct the capture backend for the current OS.
pub fn platform_capture() -> Box<dyn ScreenCapture> {
    #[cfg(target_os = "linux")]
    {
        Box::new(linux::X11Capture::new())
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::DxgiCapture::new())
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::ScreenCaptureKitCapture::new())
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        compile_error!("remote_engine: unsupported target OS");
    }
}
