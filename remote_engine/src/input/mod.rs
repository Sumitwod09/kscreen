//! Cross-platform native input injection.

use crate::error::EngineResult;

pub mod hid;

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

/// Mouse button identifiers, decoupled from any single OS's button enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// A normalized input event as received over the WebRTC DataChannel from
/// the controller. Coordinates are ALREADY normalized (`0.0..=1.0`) at
/// this point — see `crate::coordinate` for the client-canvas -> host
/// mapping — so backends only scale into device pixel space before
/// calling the native API.
#[derive(Debug, Clone, Copy)]
pub enum InputEvent {
    MouseMove { norm_x: f32, norm_y: f32 },
    MouseButton { button: MouseButton, down: bool, norm_x: f32, norm_y: f32 },
    MouseScroll { delta_x: i32, delta_y: i32 },
    /// Canonical USB HID usage-table key code. Phase 2's DataChannel
    /// payload defines this as the wire encoding so all three OS backends
    /// map from one shared source instead of each guessing a JS keycode.
    KeyEvent { hid_code: u16, down: bool },
}

#[derive(Debug, Clone, Copy)]
pub struct DisplayBounds {
    pub width: u32,
    pub height: u32,
    pub x_offset: i32,
    pub y_offset: i32,
}

pub trait InputInjector {
    /// Inject one input event against the given target display's pixel
    /// bounds (needed to convert normalized coordinates to device pixels).
    fn inject(&mut self, event: InputEvent, target: DisplayBounds) -> EngineResult<()>;
}

pub fn platform_injector() -> Box<dyn InputInjector> {
    #[cfg(target_os = "linux")]
    {
        Box::new(linux::UinputInjector::new())
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::SendInputInjector::new())
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::CgEventInjector::new())
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        compile_error!("remote_engine: unsupported target OS");
    }
}
