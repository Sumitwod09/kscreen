//! USB HID usage-table (Page 0x07 Keyboard/Keypad) to native keycode translation.
//!
//! Provides platform-agnostic conversion from canonical USB HID key codes
//! into Windows ScanCodes, Linux `input_linux::Key`, and macOS `CGKeyCode`.

/// Convert a USB HID keyboard code (Page 0x07) into a Windows hardware ScanCode.
#[allow(dead_code)]
pub fn hid_to_windows_scancode(hid_code: u16) -> Option<u16> {
    match hid_code {
        0x04 => Some(0x1E), // A
        0x05 => Some(0x30), // B
        0x06 => Some(0x2E), // C
        0x07 => Some(0x20), // D
        0x08 => Some(0x12), // E
        0x09 => Some(0x21), // F
        0x0A => Some(0x22), // G
        0x0B => Some(0x23), // H
        0x0C => Some(0x17), // I
        0x0D => Some(0x24), // J
        0x0E => Some(0x25), // K
        0x0F => Some(0x26), // L
        0x10 => Some(0x32), // M
        0x11 => Some(0x31), // N
        0x12 => Some(0x18), // O
        0x13 => Some(0x19), // P
        0x14 => Some(0x10), // Q
        0x15 => Some(0x13), // R
        0x16 => Some(0x1F), // S
        0x17 => Some(0x14), // T
        0x18 => Some(0x16), // U
        0x19 => Some(0x2F), // V
        0x1A => Some(0x11), // W
        0x1B => Some(0x2D), // X
        0x1C => Some(0x15), // Y
        0x1D => Some(0x2C), // Z
        0x1E => Some(0x02), // 1
        0x1F => Some(0x03), // 2
        0x20 => Some(0x04), // 3
        0x21 => Some(0x05), // 4
        0x22 => Some(0x06), // 5
        0x23 => Some(0x07), // 6
        0x24 => Some(0x08), // 7
        0x25 => Some(0x09), // 8
        0x26 => Some(0x0A), // 9
        0x27 => Some(0x0B), // 0
        0x28 => Some(0x1C), // Enter
        0x29 => Some(0x01), // Escape
        0x2A => Some(0x0E), // Backspace
        0x2B => Some(0x0F), // Tab
        0x2C => Some(0x39), // Space
        0x2D => Some(0x0C), // Minus
        0x2E => Some(0x0D), // Equal
        0x2F => Some(0x1A), // LeftBracket
        0x30 => Some(0x1B), // RightBracket
        0x31 => Some(0x2B), // Backslash
        0x33 => Some(0x27), // Semicolon
        0x34 => Some(0x28), // Apostrophe
        0x35 => Some(0x29), // Grave / Tilde
        0x36 => Some(0x33), // Comma
        0x37 => Some(0x34), // Dot
        0x38 => Some(0x35), // Slash
        0x39 => Some(0x3A), // CapsLock
        0x3A => Some(0x3B), // F1
        0x3B => Some(0x3C), // F2
        0x3C => Some(0x3D), // F3
        0x3D => Some(0x3E), // F4
        0x3E => Some(0x3F), // F5
        0x3F => Some(0x40), // F6
        0x40 => Some(0x41), // F7
        0x41 => Some(0x42), // F8
        0x42 => Some(0x43), // F9
        0x43 => Some(0x44), // F10
        0x44 => Some(0x57), // F11
        0x45 => Some(0x58), // F12
        0x4F => Some(0x4D), // RightArrow
        0x50 => Some(0x4B), // LeftArrow
        0x51 => Some(0x50), // DownArrow
        0x52 => Some(0x48), // UpArrow
        0xE0 => Some(0x1D), // LeftControl
        0xE1 => Some(0x2A), // LeftShift
        0xE2 => Some(0x38), // LeftAlt
        0xE3 => Some(0x5B), // LeftMeta / Win
        0xE4 => Some(0x1D), // RightControl
        0xE5 => Some(0x36), // RightShift
        0xE6 => Some(0x38), // RightAlt
        0xE7 => Some(0x5C), // RightMeta / Win
        _ => None,
    }
}

/// Convert a USB HID keyboard code (Page 0x07) into a Linux `input_linux::Key`.
#[cfg(target_os = "linux")]
pub fn hid_to_linux_key(hid_code: u16) -> Option<input_linux::Key> {
    use input_linux::Key;
    match hid_code {
        0x04 => Some(Key::A),
        0x05 => Some(Key::B),
        0x06 => Some(Key::C),
        0x07 => Some(Key::D),
        0x08 => Some(Key::E),
        0x09 => Some(Key::F),
        0x0A => Some(Key::G),
        0x0B => Some(Key::H),
        0x0C => Some(Key::I),
        0x0D => Some(Key::J),
        0x0E => Some(Key::K),
        0x0F => Some(Key::L),
        0x10 => Some(Key::M),
        0x11 => Some(Key::N),
        0x12 => Some(Key::O),
        0x13 => Some(Key::P),
        0x14 => Some(Key::Q),
        0x15 => Some(Key::R),
        0x16 => Some(Key::S),
        0x17 => Some(Key::T),
        0x18 => Some(Key::U),
        0x19 => Some(Key::V),
        0x1A => Some(Key::W),
        0x1B => Some(Key::X),
        0x1C => Some(Key::Y),
        0x1D => Some(Key::Z),
        0x1E => Some(Key::Num1),
        0x1F => Some(Key::Num2),
        0x20 => Some(Key::Num3),
        0x21 => Some(Key::Num4),
        0x22 => Some(Key::Num5),
        0x23 => Some(Key::Num6),
        0x24 => Some(Key::Num7),
        0x25 => Some(Key::Num8),
        0x26 => Some(Key::Num9),
        0x27 => Some(Key::Num0),
        0x28 => Some(Key::Enter),
        0x29 => Some(Key::Esc),
        0x2A => Some(Key::Backspace),
        0x2B => Some(Key::Tab),
        0x2C => Some(Key::Space),
        0x2D => Some(Key::Minus),
        0x2E => Some(Key::Equal),
        0x2F => Some(Key::LeftBrace),
        0x30 => Some(Key::RightBrace),
        0x31 => Some(Key::Backslash),
        0x33 => Some(Key::Semicolon),
        0x34 => Some(Key::Apostrophe),
        0x35 => Some(Key::Grave),
        0x36 => Some(Key::Comma),
        0x37 => Some(Key::Dot),
        0x38 => Some(Key::Slash),
        0x39 => Some(Key::CapsLock),
        0x3A => Some(Key::F1),
        0x3B => Some(Key::F2),
        0x3C => Some(Key::F3),
        0x3D => Some(Key::F4),
        0x3E => Some(Key::F5),
        0x3F => Some(Key::F6),
        0x40 => Some(Key::F7),
        0x41 => Some(Key::F8),
        0x42 => Some(Key::F9),
        0x43 => Some(Key::F10),
        0x44 => Some(Key::F11),
        0x45 => Some(Key::F12),
        0x4F => Some(Key::Right),
        0x50 => Some(Key::Left),
        0x51 => Some(Key::Down),
        0x52 => Some(Key::Up),
        0xE0 => Some(Key::LeftCtrl),
        0xE1 => Some(Key::LeftShift),
        0xE2 => Some(Key::LeftAlt),
        0xE3 => Some(Key::LeftMeta),
        0xE4 => Some(Key::RightCtrl),
        0xE5 => Some(Key::RightShift),
        0xE6 => Some(Key::RightAlt),
        0xE7 => Some(Key::RightMeta),
        _ => None,
    }
}

/// Convert a USB HID keyboard code (Page 0x07) into a macOS Virtual KeyCode (`CGKeyCode`).
#[allow(dead_code)]
pub fn hid_to_macos_cgkeycode(hid_code: u16) -> Option<u16> {
    match hid_code {
        0x04 => Some(0x00), // A
        0x05 => Some(0x0B), // B
        0x06 => Some(0x08), // C
        0x07 => Some(0x02), // D
        0x08 => Some(0x0E), // E
        0x09 => Some(0x03), // F
        0x0A => Some(0x05), // G
        0x0B => Some(0x04), // H
        0x0C => Some(0x22), // I
        0x0D => Some(0x26), // J
        0x0E => Some(0x28), // K
        0x0F => Some(0x25), // L
        0x10 => Some(0x2E), // M
        0x11 => Some(0x2D), // N
        0x12 => Some(0x1F), // O
        0x13 => Some(0x23), // P
        0x14 => Some(0x0C), // Q
        0x15 => Some(0x0F), // R
        0x16 => Some(0x01), // S
        0x17 => Some(0x11), // T
        0x18 => Some(0x20), // U
        0x19 => Some(0x09), // V
        0x1A => Some(0x0D), // W
        0x1B => Some(0x07), // X
        0x1C => Some(0x10), // Y
        0x1D => Some(0x06), // Z
        0x1E => Some(0x12), // 1
        0x1F => Some(0x13), // 2
        0x20 => Some(0x14), // 3
        0x21 => Some(0x15), // 4
        0x22 => Some(0x17), // 5
        0x23 => Some(0x16), // 6
        0x24 => Some(0x1A), // 7
        0x25 => Some(0x1C), // 8
        0x26 => Some(0x19), // 9
        0x27 => Some(0x1D), // 0
        0x28 => Some(0x24), // Return
        0x29 => Some(0x35), // Escape
        0x2A => Some(0x33), // Delete / Backspace
        0x2B => Some(0x30), // Tab
        0x2C => Some(0x31), // Space
        0x2D => Some(0x1B), // Minus
        0x2E => Some(0x18), // Equal
        0x2F => Some(0x21), // LeftBracket
        0x30 => Some(0x1E), // RightBracket
        0x31 => Some(0x2A), // Backslash
        0x33 => Some(0x29), // Semicolon
        0x34 => Some(0x27), // Quote
        0x35 => Some(0x32), // Backquote
        0x36 => Some(0x2B), // Comma
        0x37 => Some(0x2F), // Period
        0x38 => Some(0x2C), // Slash
        0x39 => Some(0x39), // CapsLock
        0x3A => Some(0x7A), // F1
        0x3B => Some(0x78), // F2
        0x3C => Some(0x63), // F3
        0x3D => Some(0x76), // F4
        0x3E => Some(0x60), // F5
        0x3F => Some(0x61), // F6
        0x40 => Some(0x62), // F7
        0x41 => Some(0x64), // F8
        0x42 => Some(0x65), // F9
        0x43 => Some(0x6D), // F10
        0x44 => Some(0x67), // F11
        0x45 => Some(0x6F), // F12
        0x4F => Some(0x7C), // RightArrow
        0x50 => Some(0x7B), // LeftArrow
        0x51 => Some(0x7D), // DownArrow
        0x52 => Some(0x7E), // UpArrow
        0xE0 => Some(0x3B), // LeftControl
        0xE1 => Some(0x38), // LeftShift
        0xE2 => Some(0x3A), // LeftOption / Alt
        0xE3 => Some(0x37), // LeftCommand / Meta
        0xE4 => Some(0x3E), // RightControl
        0xE5 => Some(0x3C), // RightShift
        0xE6 => Some(0x3D), // RightOption / Alt
        0xE7 => Some(0x36), // RightCommand / Meta
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_windows_scancode_mapping() {
        assert_eq!(hid_to_windows_scancode(0x04), Some(0x1E)); // A
        assert_eq!(hid_to_windows_scancode(0x28), Some(0x1C)); // Enter
        assert_eq!(hid_to_windows_scancode(0xE0), Some(0x1D)); // LeftCtrl
        assert_eq!(hid_to_windows_scancode(0xFFFF), None);
    }

    #[test]
    fn test_macos_cgkeycode_mapping() {
        assert_eq!(hid_to_macos_cgkeycode(0x04), Some(0x00)); // A
        assert_eq!(hid_to_macos_cgkeycode(0x29), Some(0x35)); // Escape
        assert_eq!(hid_to_macos_cgkeycode(0xE3), Some(0x37)); // LeftCommand
        assert_eq!(hid_to_macos_cgkeycode(0xFFFF), None);
    }
}
