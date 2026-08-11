//! WebRTC DataChannel wire protocol & message serialization schemas.
//!
//! Defines JSON schemas for input control payloads, host permission updates,
//! clipboard synchronization, side-channel file transfers, and latency RTT pings.

use crate::input::{InputEvent, MouseButton};
use crate::permissions::HostPermissions;
use serde::{Deserialize, Serialize};

/// High-frequency JSON wire payload sent over the WebRTC `RTCDataChannel`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ControlMessage {
    /// Remote mouse movement payload.
    MouseMove { norm_x: f32, norm_y: f32 },
    /// Remote mouse click payload.
    MouseButton {
        button: MouseButtonPayload,
        down: bool,
        norm_x: f32,
        norm_y: f32,
    },
    /// Remote mouse scroll wheel payload.
    MouseScroll { delta_x: i32, delta_y: i32 },
    /// Remote keyboard usage payload.
    KeyEvent { hid_code: u16, down: bool },
    /// Host permission update sent to controller.
    PermissionsUpdate { permissions: HostPermissions },
    /// Latency network telemetry ping.
    Ping { timestamp_ms: u64 },
    /// Latency network telemetry pong response.
    Pong { timestamp_ms: u64 },
    /// Clipboard text payload for clipboard sync.
    ClipboardText { content: String },
    /// Side-channel file transfer chunk payload.
    FileChunk {
        file_id: String,
        chunk_index: u32,
        total_chunks: u32,
        data_base64: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseButtonPayload {
    Left,
    Right,
    Middle,
}

impl From<MouseButton> for MouseButtonPayload {
    fn from(b: MouseButton) -> Self {
        match b {
            MouseButton::Left => MouseButtonPayload::Left,
            MouseButton::Right => MouseButtonPayload::Right,
            MouseButton::Middle => MouseButtonPayload::Middle,
        }
    }
}

impl From<MouseButtonPayload> for MouseButton {
    fn from(b: MouseButtonPayload) -> Self {
        match b {
            MouseButtonPayload::Left => MouseButton::Left,
            MouseButtonPayload::Right => MouseButton::Right,
            MouseButtonPayload::Middle => MouseButton::Middle,
        }
    }
}

impl ControlMessage {
    /// Try converting a wire `ControlMessage` into an engine `InputEvent`.
    pub fn to_input_event(&self) -> Option<InputEvent> {
        match self {
            ControlMessage::MouseMove { norm_x, norm_y } => Some(InputEvent::MouseMove {
                norm_x: *norm_x,
                norm_y: *norm_y,
            }),
            ControlMessage::MouseButton {
                button,
                down,
                norm_x,
                norm_y,
            } => Some(InputEvent::MouseButton {
                button: (*button).into(),
                down: *down,
                norm_x: *norm_x,
                norm_y: *norm_y,
            }),
            ControlMessage::MouseScroll { delta_x, delta_y } => Some(InputEvent::MouseScroll {
                delta_x: *delta_x,
                delta_y: *delta_y,
            }),
            ControlMessage::KeyEvent { hid_code, down } => Some(InputEvent::KeyEvent {
                hid_code: *hid_code,
                down: *down,
            }),
            _ => None,
        }
    }

    /// Serialize this message to JSON string.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Deserialize a JSON string to `ControlMessage`.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mouse_move_json_roundtrip() {
        let msg = ControlMessage::MouseMove {
            norm_x: 0.75,
            norm_y: 0.25,
        };
        let json = msg.to_json().unwrap();
        assert!(json.contains("\"type\":\"mouse_move\""));

        let deserialized = ControlMessage::from_json(&json).unwrap();
        if let ControlMessage::MouseMove { norm_x, norm_y } = deserialized {
            assert_eq!(norm_x, 0.75);
            assert_eq!(norm_y, 0.25);
        } else {
            panic!("deserialization mismatch");
        }
    }

    #[test]
    fn test_key_event_conversion() {
        let msg = ControlMessage::KeyEvent {
            hid_code: 0x04,
            down: true,
        };
        let ev = msg.to_input_event().unwrap();
        if let InputEvent::KeyEvent { hid_code, down } = ev {
            assert_eq!(hid_code, 0x04);
            assert!(down);
        } else {
            panic!("conversion failed");
        }
    }
}
