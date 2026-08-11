//! macOS input injection via `CGEvent`.
//!
//! ⚠ UNTESTED IN THIS ENVIRONMENT — no macOS toolchain in this sandbox.
//! Structurally follows the `core-graphics` crate's `CGEvent` API; the
//! host process needs Accessibility permission (System Settings ->
//! Privacy & Security -> Accessibility) granted by the user or these calls
//! fail silently at the OS level — that consent prompt is a UX requirement
//! for Phase 3/4, not something this module can work around.

use super::{DisplayBounds, InputEvent, InputInjector, MouseButton};
use crate::error::{EngineError, EngineResult};
use core_graphics::event::{
    CGEvent, CGEventTapLocation, CGEventType, CGMouseButton, ScrollEventUnit,
};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use core_graphics::geometry::CGPoint;

pub struct CgEventInjector {
    source: Option<CGEventSource>,
}

impl CgEventInjector {
    pub fn new() -> Self {
        Self { source: None }
    }

    fn source(&mut self) -> EngineResult<&CGEventSource> {
        if self.source.is_none() {
            let src = CGEventSource::new(CGEventSourceStateID::HIDSystemState)
                .map_err(|_| EngineError::InputInject("CGEventSource::new failed".into()))?;
            self.source = Some(src);
        }
        Ok(self.source.as_ref().unwrap())
    }
}

impl InputInjector for CgEventInjector {
    fn inject(&mut self, event: InputEvent, target: DisplayBounds) -> EngineResult<()> {
        match event {
            InputEvent::MouseMove { norm_x, norm_y } => {
                let (px, py) =
                    crate::coordinate::normalized_to_pixels(norm_x, norm_y, target.width, target.height);
                let point = CGPoint::new(
                    (target.x_offset + px) as f64,
                    (target.y_offset + py) as f64,
                );
                let source = self.source()?;
                let ev = CGEvent::new_mouse_event(
                    source.clone(),
                    CGEventType::MouseMoved,
                    point,
                    CGMouseButton::Left,
                )
                .map_err(|_| EngineError::InputInject("new_mouse_event(move) failed".into()))?;
                ev.post(CGEventTapLocation::HID);
                Ok(())
            }
            InputEvent::MouseButton { button, down, norm_x, norm_y } => {
                let (px, py) =
                    crate::coordinate::normalized_to_pixels(norm_x, norm_y, target.width, target.height);
                let point = CGPoint::new(
                    (target.x_offset + px) as f64,
                    (target.y_offset + py) as f64,
                );
                let cg_button = match button {
                    MouseButton::Left => CGMouseButton::Left,
                    MouseButton::Right => CGMouseButton::Right,
                    MouseButton::Middle => CGMouseButton::Center,
                };
                let event_type = match (button, down) {
                    (MouseButton::Left, true) => CGEventType::LeftMouseDown,
                    (MouseButton::Left, false) => CGEventType::LeftMouseUp,
                    (MouseButton::Right, true) => CGEventType::RightMouseDown,
                    (MouseButton::Right, false) => CGEventType::RightMouseUp,
                    // Middle-button events use the generic "OtherMouse" type on CGEvent.
                    (MouseButton::Middle, true) => CGEventType::OtherMouseDown,
                    (MouseButton::Middle, false) => CGEventType::OtherMouseUp,
                };
                let source = self.source()?;
                let ev = CGEvent::new_mouse_event(source.clone(), event_type, point, cg_button)
                    .map_err(|_| EngineError::InputInject("new_mouse_event(button) failed".into()))?;
                ev.post(CGEventTapLocation::HID);
                Ok(())
            }
            InputEvent::MouseScroll { delta_x, delta_y } => {
                let source = self.source()?;
                let ev = CGEvent::new_scroll_event(
                    source.clone(),
                    ScrollEventUnit::PIXEL,
                    2, // wheel count: vertical + horizontal
                    delta_y,
                    delta_x,
                    0,
                )
                .map_err(|_| EngineError::InputInject("new_scroll_event failed".into()))?;
                ev.post(CGEventTapLocation::HID);
                Ok(())
            }
            InputEvent::KeyEvent { hid_code, down } => {
                let cg_keycode = crate::input::hid::hid_to_macos_cgkeycode(hid_code).ok_or_else(|| {
                    EngineError::InputInject(format!("unmapped HID keycode: {hid_code:#04X}"))
                })?;
                let source = self.source()?;
                let ev = CGEvent::new_keyboard_event(source.clone(), cg_keycode, down)
                    .map_err(|_| EngineError::InputInject("new_keyboard_event failed".into()))?;
                ev.post(CGEventTapLocation::HID);
                Ok(())
            }
        }
    }
}
