//! Host permission controls and security policy enforcement.
//!
//! Provides runtime toggles to allow or block mouse input, keyboard input,
//! clipboard synchronization, and file transfer operations during an active
//! remote desktop session.

use crate::input::InputEvent;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};

/// Host permissions active for a remote control session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostPermissions {
    /// Allow remote mouse movement, clicks, and scroll.
    pub allow_mouse_input: bool,
    /// Allow remote key presses and combinations.
    pub allow_keyboard_input: bool,
    /// Allow remote clipboard read/write sync.
    pub allow_clipboard_sync: bool,
    /// Allow remote file transfer operations.
    pub allow_file_transfer: bool,
}

impl Default for HostPermissions {
    fn default() -> Self {
        Self {
            allow_mouse_input: true,
            allow_keyboard_input: true,
            allow_clipboard_sync: true,
            allow_file_transfer: true,
        }
    }
}

impl HostPermissions {
    /// Full permissions (unrestricted control).
    pub fn allow_all() -> Self {
        Self::default()
    }

    /// Read-only permissions (view-only screen sharing without control).
    pub fn view_only() -> Self {
        Self {
            allow_mouse_input: false,
            allow_keyboard_input: false,
            allow_clipboard_sync: false,
            allow_file_transfer: false,
        }
    }
}

/// Thread-safe controller for dynamically querying and updating host session permissions.
#[derive(Debug, Clone)]
pub struct PermissionController {
    permissions: Arc<RwLock<HostPermissions>>,
}

impl Default for PermissionController {
    fn default() -> Self {
        Self::new(HostPermissions::default())
    }
}

impl PermissionController {
    /// Create a new permission controller initialized with the given policy.
    pub fn new(initial: HostPermissions) -> Self {
        Self {
            permissions: Arc::new(RwLock::new(initial)),
        }
    }

    /// Retrieve the current snapshot of active permissions.
    pub fn current(&self) -> HostPermissions {
        *self.permissions.read().unwrap_or_else(|e| e.into_inner())
    }

    /// Update active session permissions.
    pub fn update(&self, new_permissions: HostPermissions) {
        if let Ok(mut guard) = self.permissions.write() {
            *guard = new_permissions;
        }
    }

    /// Check if a specific input event is allowed under current permissions.
    pub fn is_input_allowed(&self, event: &InputEvent) -> bool {
        let current = self.current();
        match event {
            InputEvent::MouseMove { .. }
            | InputEvent::MouseButton { .. }
            | InputEvent::MouseScroll { .. } => current.allow_mouse_input,
            InputEvent::KeyEvent { .. } => current.allow_keyboard_input,
        }
    }

    /// Check if clipboard synchronization is allowed under current permissions.
    pub fn is_clipboard_allowed(&self) -> bool {
        self.current().allow_clipboard_sync
    }

    /// Check if file transfer is allowed under current permissions.
    pub fn is_file_transfer_allowed(&self) -> bool {
        self.current().allow_file_transfer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::MouseButton;

    #[test]
    fn test_view_only_blocks_input() {
        let controller = PermissionController::new(HostPermissions::view_only());
        let mouse_ev = InputEvent::MouseMove {
            norm_x: 0.5,
            norm_y: 0.5,
        };
        let key_ev = InputEvent::KeyEvent {
            hid_code: 0x04,
            down: true,
        };

        assert!(!controller.is_input_allowed(&mouse_ev));
        assert!(!controller.is_input_allowed(&key_ev));
        assert!(!controller.is_clipboard_allowed());
        assert!(!controller.is_file_transfer_allowed());
    }

    #[test]
    fn test_dynamic_permission_update() {
        let controller = PermissionController::default();
        let key_ev = InputEvent::KeyEvent {
            hid_code: 0x04,
            down: true,
        };

        assert!(controller.is_input_allowed(&key_ev));

        // Disable keyboard input dynamically
        let mut perms = controller.current();
        perms.allow_keyboard_input = false;
        controller.update(perms);

        assert!(!controller.is_input_allowed(&key_ev));
        assert!(controller.is_input_allowed(&InputEvent::MouseButton {
            button: MouseButton::Left,
            down: true,
            norm_x: 0.1,
            norm_y: 0.1
        }));
    }
}
