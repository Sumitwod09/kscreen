//! Linux input injection via `/dev/uinput`.
//!
//! Requires the process to have access to `/dev/uinput` (root, or a udev
//! rule granting the running user's group write access). This operates at
//! the kernel evdev layer rather than through the display server, so it
//! works under both X11 and Wayland sessions — the same approach
//! Barrier/Synergy-style tools use for Linux input injection.

use super::{DisplayBounds, InputEvent, InputInjector, MouseButton};
use crate::error::{EngineError, EngineResult};
use input_linux::sys::input_event;
use input_linux::{
    EventKind, EventTime, InputEvent as WireEvent, InputId, Key, KeyEvent as UKeyEvent, KeyState,
    RelativeAxis, RelativeEvent, UInputHandle,
};
use std::fs::{File, OpenOptions};

pub struct UinputInjector {
    handle: Option<UInputHandle<File>>,
    /// Last pixel position we told the device about, so absolute
    /// normalized moves can be converted into the relative deltas
    /// `/dev/uinput`'s virtual mouse expects.
    last_pos: Option<(i32, i32)>,
}

impl UinputInjector {
    pub fn new() -> Self {
        Self {
            handle: None,
            last_pos: None,
        }
    }

    fn ensure_device(&mut self) -> EngineResult<()> {
        if self.handle.is_some() {
            return Ok(());
        }
        let file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/uinput")
            .map_err(|e| {
                EngineError::InputInject(format!(
                    "open /dev/uinput failed: {e} (needs root, or an input-group udev rule)"
                ))
            })?;
        let handle = UInputHandle::new(file);

        handle
            .set_evbit(EventKind::Key)
            .map_err(|e| EngineError::InputInject(format!("set_evbit(Key) failed: {e}")))?;
        handle
            .set_evbit(EventKind::Relative)
            .map_err(|e| EngineError::InputInject(format!("set_evbit(Relative) failed: {e}")))?;

        for key in [Key::ButtonLeft, Key::ButtonRight, Key::ButtonMiddle] {
            handle
                .set_keybit(key)
                .map_err(|e| EngineError::InputInject(format!("set_keybit failed: {e}")))?;
        }
        for hid_code in 0x04..=0xE7 {
            if let Some(key) = crate::input::hid::hid_to_linux_key(hid_code) {
                let _ = handle.set_keybit(key);
            }
        }

        handle
            .set_relbit(RelativeAxis::X)
            .map_err(|e| EngineError::InputInject(format!("set_relbit(X) failed: {e}")))?;
        handle
            .set_relbit(RelativeAxis::Y)
            .map_err(|e| EngineError::InputInject(format!("set_relbit(Y) failed: {e}")))?;
        handle
            .set_relbit(RelativeAxis::Wheel)
            .map_err(|e| EngineError::InputInject(format!("set_relbit(Wheel) failed: {e}")))?;

        handle
            .create(
                &InputId {
                    bustype: 0x03, // BUS_USB
                    vendor: 0x1234,
                    product: 0x5678,
                    version: 1,
                },
                b"remote-engine-virtual-hid",
                0,
                &[],
            )
            .map_err(|e| EngineError::InputInject(format!("uinput create failed: {e}")))?;

        self.handle = Some(handle);
        Ok(())
    }

    /// `UInputHandle::write` wants raw kernel `input_event` structs, not
    /// the crate's typed wrapper — every typed event (`KeyEvent`,
    /// `RelativeEvent`, ...) converts via `Into<input_event>`.
    fn emit<E: Into<WireEvent> + Copy>(&self, events: &[E]) -> EngineResult<()> {
        let handle = self
            .handle
            .as_ref()
            .ok_or_else(|| EngineError::InputInject("device not initialized".into()))?;
        let raw: Vec<input_event> = events
            .iter()
            .copied()
            .map(|e| input_event::from(e.into()))
            .collect();
        handle
            .write(&raw)
            .map_err(|e| EngineError::InputInject(format!("uinput write failed: {e}")))?;
        Ok(())
    }
}

impl InputInjector for UinputInjector {
    fn inject(&mut self, event: InputEvent, target: DisplayBounds) -> EngineResult<()> {
        self.ensure_device()?;

        match event {
            InputEvent::MouseMove { norm_x, norm_y } => {
                let (px, py) = crate::coordinate::normalized_to_pixels(
                    norm_x,
                    norm_y,
                    target.width,
                    target.height,
                );
                let (dx, dy) = match self.last_pos {
                    Some((lx, ly)) => (px - lx, py - ly),
                    None => (0, 0),
                };
                self.last_pos = Some((px, py));
                self.emit(&[
                    RelativeEvent::new(EventTime::default(), RelativeAxis::X, dx),
                    RelativeEvent::new(EventTime::default(), RelativeAxis::Y, dy),
                ])
            }
            InputEvent::MouseButton { button, down, norm_x, norm_y } => {
                // Sync position before the click lands so it hits the
                // right on-screen element.
                self.inject(InputEvent::MouseMove { norm_x, norm_y }, target)?;
                let key = match button {
                    MouseButton::Left => Key::ButtonLeft,
                    MouseButton::Right => Key::ButtonRight,
                    MouseButton::Middle => Key::ButtonMiddle,
                };
                let state = if down { KeyState::PRESSED } else { KeyState::RELEASED };
                self.emit(&[UKeyEvent::new(EventTime::default(), key, state)])
            }
            InputEvent::MouseScroll { delta_x: _, delta_y } => {
                // TODO: horizontal scroll needs RelativeAxis::HWheel wired
                // into ensure_device's set_relbit calls too; only vertical
                // is enabled for Phase 1.
                self.emit(&[RelativeEvent::new(
                    EventTime::default(),
                    RelativeAxis::Wheel,
                    delta_y,
                )])
            }
            InputEvent::KeyEvent { hid_code, down } => {
                let key = crate::input::hid::hid_to_linux_key(hid_code).ok_or_else(|| {
                    EngineError::InputInject(format!("unmapped HID keycode: {hid_code:#04X}"))
                })?;
                let state = if down { KeyState::PRESSED } else { KeyState::RELEASED };
                self.emit(&[UKeyEvent::new(EventTime::default(), key, state)])
            }
        }
    }
}
