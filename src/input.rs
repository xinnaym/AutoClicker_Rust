use std::mem::size_of;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE,
    KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT,
};

const XBUTTON1: u32 = 0x0001;
const XBUTTON2: u32 = 0x0002;

use crate::config::{InputTarget, MouseButton};

pub fn send_down(target: InputTarget) {
    match target {
        InputTarget::Mouse(btn) => send_mouse(btn, false),
        InputTarget::Keyboard(vk) => send_key(vk, false),
    }
}

pub fn send_up(target: InputTarget) {
    match target {
        InputTarget::Mouse(btn) => send_mouse(btn, true),
        InputTarget::Keyboard(vk) => send_key(vk, true),
    }
}

fn send_mouse(button: MouseButton, is_up: bool) {
    let (flags, mouse_data) = match (button, is_up) {
        (MouseButton::Left, false) => (MOUSEEVENTF_LEFTDOWN, 0),
        (MouseButton::Left, true) => (MOUSEEVENTF_LEFTUP, 0),
        (MouseButton::Right, false) => (MOUSEEVENTF_RIGHTDOWN, 0),
        (MouseButton::Right, true) => (MOUSEEVENTF_RIGHTUP, 0),
        (MouseButton::Middle, false) => (MOUSEEVENTF_MIDDLEDOWN, 0),
        (MouseButton::Middle, true) => (MOUSEEVENTF_MIDDLEUP, 0),
        (MouseButton::X1, false) => (MOUSEEVENTF_XDOWN, XBUTTON1),
        (MouseButton::X1, true) => (MOUSEEVENTF_XUP, XBUTTON1),
        (MouseButton::X2, false) => (MOUSEEVENTF_XDOWN, XBUTTON2),
        (MouseButton::X2, true) => (MOUSEEVENTF_XUP, XBUTTON2),
    };

    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: mouse_data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    unsafe {
        SendInput(1, &input, size_of::<INPUT>() as i32);
    }
}

fn send_key(vk: u16, is_up: bool) {
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
    let mut flags = if is_extended_key(vk) {
        KEYEVENTF_EXTENDEDKEY
    } else {
        0
    };
    if is_up {
        flags |= KEYEVENTF_KEYUP;
    }

    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    unsafe {
        SendInput(1, &input, size_of::<INPUT>() as i32);
    }
}

/// Returns true for virtual keys that require `KEYEVENTF_EXTENDEDKEY` in `SendInput`.
pub fn is_extended_key(vk: u16) -> bool {
    matches!(
        vk,
        0x21..=0x28 // PageUp, PageDown, End, Home, Arrow keys
            | 0x2D  // Insert
            | 0x2E  // Delete
            | 0x5B  // Left Win
            | 0x5C  // Right Win
            | 0x5D  // Apps
            | 0x6F  // Numpad Divide
            | 0x90  // NumLock
            | 0xA3  // Right Ctrl
            | 0xA5  // Right Alt
    )
}

pub fn is_key_pressed(vk: u16) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

/// Scans keyboard virtual-key codes and returns the first currently pressed key.
pub fn detect_pressed_vk() -> Option<u16> {
    for vk in 0x08u16..=0xFEu16 {
        // Skip left/right specific modifier duplicates so generic VK_SHIFT/CONTROL/MENU win.
        if matches!(vk, 0xA0..=0xA5) {
            continue;
        }
        if is_key_pressed(vk) {
            return Some(vk);
        }
    }
    None
}

pub const COMMON_KEYS: &[(u16, &str)] = &[
    (0x70, "F1"),
    (0x71, "F2"),
    (0x72, "F3"),
    (0x73, "F4"),
    (0x74, "F5"),
    (0x75, "F6"),
    (0x76, "F7"),
    (0x77, "F8"),
    (0x78, "F9"),
    (0x79, "F10"),
    (0x7A, "F11"),
    (0x7B, "F12"),
    (0x20, "Space"),
    (0x0D, "Enter"),
    (0x09, "Tab"),
    (0x10, "Shift"),
    (0x11, "Ctrl"),
    (0x12, "Alt"),
    (0x1B, "Esc"),
    (0x08, "Backspace"),
    (0x2D, "Insert"),
    (0x2E, "Delete"),
    (0x24, "Home"),
    (0x23, "End"),
    (0x21, "PageUp"),
    (0x22, "PageDown"),
    (0x26, "Up"),
    (0x28, "Down"),
    (0x25, "Left"),
    (0x27, "Right"),
    (0x41, "A"),
    (0x42, "B"),
    (0x43, "C"),
    (0x44, "D"),
    (0x45, "E"),
    (0x46, "F"),
    (0x47, "G"),
    (0x48, "H"),
    (0x49, "I"),
    (0x4A, "J"),
    (0x4B, "K"),
    (0x4C, "L"),
    (0x4D, "M"),
    (0x4E, "N"),
    (0x4F, "O"),
    (0x50, "P"),
    (0x51, "Q"),
    (0x52, "R"),
    (0x53, "S"),
    (0x54, "T"),
    (0x55, "U"),
    (0x56, "V"),
    (0x57, "W"),
    (0x58, "X"),
    (0x59, "Y"),
    (0x5A, "Z"),
    (0x30, "0"),
    (0x31, "1"),
    (0x32, "2"),
    (0x33, "3"),
    (0x34, "4"),
    (0x35, "5"),
    (0x36, "6"),
    (0x37, "7"),
    (0x38, "8"),
    (0x39, "9"),
];

pub fn vk_name(vk: u16) -> String {
    if let Some((_, name)) = COMMON_KEYS.iter().find(|&&(code, _)| code == vk) {
        return (*name).to_string();
    }
    format!("VK_0x{vk:02X}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vk_name_resolves_known_and_unknown_codes() {
        assert_eq!(vk_name(0x75), "F6");
        assert_eq!(vk_name(0x20), "Space");
        assert_eq!(vk_name(0x45), "E");
        assert_eq!(vk_name(0xE1), "VK_0xE1");
    }

    #[test]
    fn extended_key_flags_match_navigation_keys() {
        assert!(is_extended_key(0x2D)); // Insert
        assert!(is_extended_key(0x26)); // Up
        assert!(!is_extended_key(0x41)); // A
    }
}
