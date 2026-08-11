//! Windows input injection via `SendInput`.
//!
//! ⚠ UNTESTED IN THIS ENVIRONMENT — no Windows toolchain in this sandbox.
//! `SendInput`'s call shape is straightforward relative to DXGI, so this
//! is closer to a real implementation than the capture stub, but it has
//! not been run against a live desktop and needs validation (in
//! particular: UIPI — SendInput silently no-ops against higher-integrity
//! windows unless the host process is itself elevated, which is exactly
//! the problem Phase 4's SYSTEM service wrapper exists to solve).

use super::{DisplayBounds, InputEvent, InputInjector, MouseButton};
use crate::error::{EngineError, EngineResult};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_SCANCODE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEINPUT, VIRTUAL_KEY,
};

pub struct SendInputInjector;

impl SendInputInjector {
    pub fn new() -> Self {
        Self
    }

    /// `SendInput`'s absolute-mode mouse coordinates are normalized to
    /// `0..=65535` across the *virtual* desktop, not raw pixels — this is
    /// a different normalization than our own wire protocol and easy to
    /// conflate with it, which is exactly the kind of bug this comment is
    /// here to prevent.
    fn to_absolute_65536(px: i32, width: u32, py: i32, height: u32) -> (i32, i32) {
        let x = if width > 1 { px * 65535 / (width as i32 - 1) } else { 0 };
        let y = if height > 1 { py * 65535 / (height as i32 - 1) } else { 0 };
        (x, y)
    }

    fn send(&self, inputs: &[INPUT]) -> EngineResult<()> {
        let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            return Err(EngineError::InputInject(format!(
                "SendInput only accepted {sent}/{} events (blocked by UIPI or another process?)",
                inputs.len()
            )));
        }
        Ok(())
    }
}

impl InputInjector for SendInputInjector {
    fn inject(&mut self, event: InputEvent, target: DisplayBounds) -> EngineResult<()> {
        match event {
            InputEvent::MouseMove { norm_x, norm_y } => {
                let (px, py) =
                    crate::coordinate::normalized_to_pixels(norm_x, norm_y, target.width, target.height);
                let (ax, ay) = Self::to_absolute_65536(px, target.width, py, target.height);
                let mi = MOUSEINPUT {
                    dx: ax,
                    dy: ay,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
                    time: 0,
                    dwExtraInfo: 0,
                };
                self.send(&[INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }])
            }
            InputEvent::MouseButton { button, down, norm_x, norm_y } => {
                self.inject(InputEvent::MouseMove { norm_x, norm_y }, target)?;
                let flag = match (button, down) {
                    (MouseButton::Left, true) => MOUSEEVENTF_LEFTDOWN,
                    (MouseButton::Left, false) => MOUSEEVENTF_LEFTUP,
                    (MouseButton::Right, true) => MOUSEEVENTF_RIGHTDOWN,
                    (MouseButton::Right, false) => MOUSEEVENTF_RIGHTUP,
                    (MouseButton::Middle, true) => MOUSEEVENTF_MIDDLEDOWN,
                    (MouseButton::Middle, false) => MOUSEEVENTF_MIDDLEUP,
                };
                let mi = MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: flag,
                    time: 0,
                    dwExtraInfo: 0,
                };
                self.send(&[INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }])
            }
            InputEvent::MouseScroll { delta_x: _, delta_y } => {
                let mi = MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: delta_y as u32,
                    dwFlags: MOUSEEVENTF_WHEEL,
                    time: 0,
                    dwExtraInfo: 0,
                };
                self.send(&[INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }])
            }
            InputEvent::KeyEvent { hid_code, down } => {
                let scan_code = crate::input::hid::hid_to_windows_scancode(hid_code).ok_or_else(|| {
                    EngineError::InputInject(format!("unmapped HID keycode: {hid_code:#04X}"))
                })?;
                let mut flags = KEYEVENTF_SCANCODE;
                if !down {
                    flags |= KEYEVENTF_KEYUP;
                }
                let ki = KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: scan_code,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                };
                self.send(&[INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 { ki },
                }])
            }
        }
    }
}
