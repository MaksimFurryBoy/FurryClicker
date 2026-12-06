//! Тонкие привязки к Win32: клики, клавиши, курсор, экран.
#![allow(clippy::missing_safety_doc)]

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
pub const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
pub const MOUSEEVENTF_RIGHTDOWN: u32 = 0x0008;
pub const MOUSEEVENTF_RIGHTUP: u32 = 0x0010;
pub const MOUSEEVENTF_MIDDLEDOWN: u32 = 0x0020;
pub const MOUSEEVENTF_MIDDLEUP: u32 = 0x0040;

pub const KEYEVENTF_KEYUP: u32 = 0x0002;
pub const MOUSEEVENTF_ABSOLUTE: u32 = 0x8000;

const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;

#[link(name = "user32")]
extern "system" {
    fn mouse_event(flags: u32, dx: u32, dy: u32, data: u32, extra: usize);
    fn keybd_event(vk: u8, scan: u8, flags: u32, extra: usize);
    fn GetAsyncKeyState(vk: i32) -> i16;
    fn GetCursorPos(point: *mut Point) -> i32;
    fn SetCursorPos(x: i32, y: i32) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
}

extern "system" {
    fn WindowFromPoint(p: Point) -> isize;
    fn IsWindowVisible(w: isize) -> i32;
    fn GetAncestor(w: isize, flags: u32) -> isize;
}

const GA_ROOT: u32 = 2;

/// Виден ли (на экране) какой-либо видимый элемент интерфейса в точке:
/// он принадлежит нашему процессу и видимое окно — не нулевое.
/// Точка на экране принадлежит какому-то видимому окну нашего процесса (клиентская область).
pub fn point_in_our_window(x: i32, y: i32, our_pid: u32) -> bool {
    unsafe {
        let h = WindowFromPoint(Point { x, y });
        if h == 0 || IsWindowVisible(h) == 0 {
            return false;
        }
        let root = GetAncestor(h, GA_ROOT);
        let root = if root == 0 { h } else { root };
        if IsWindowVisible(root) == 0 {
            return false;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(root, &mut pid);
        pid == our_pid
    }
}

#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(period: u32) -> u32;
}

pub fn set_timer_resolution() {
    unsafe {
        timeBeginPeriod(1);
    }
}

pub fn cursor_pos() -> (i32, i32) {
    let mut p = Point::default();
    unsafe {
        GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

pub fn set_cursor(x: i32, y: i32) {
    unsafe {
        SetCursorPos(x, y);
    }
}

pub fn screen_size() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

pub fn is_down(vk: u32) -> bool {
    if vk == 0 {
        return false;
    }
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

/// Переводит экранные координаты в абсолютные (0..65535) для mouse_event.
fn abs(x: i32, y: i32) -> (u32, u32) {
    let (sw, sh) = screen_size();
    let ax = ((x.max(0) as i64 * 65535) / sw.max(1) as i64) as u32;
    let ay = ((y.max(0) as i64 * 65535) / sh.max(1) as i64) as u32;
    (ax, ay)
}

pub fn mouse_down_at(x: i32, y: i32, button: &str) {
    let flag = match button {
        "right" => MOUSEEVENTF_RIGHTDOWN,
        "middle" => MOUSEEVENTF_MIDDLEDOWN,
        _ => MOUSEEVENTF_LEFTDOWN,
    };
    let (ax, ay) = abs(x, y);
    unsafe { mouse_event(flag | MOUSEEVENTF_ABSOLUTE, ax, ay, 0, 0) }
}

pub fn mouse_up_at(x: i32, y: i32, button: &str) {
    let flag = match button {
        "right" => MOUSEEVENTF_RIGHTUP,
        "middle" => MOUSEEVENTF_MIDDLEUP,
        _ => MOUSEEVENTF_LEFTUP,
    };
    let (ax, ay) = abs(x, y);
    unsafe { mouse_event(flag | MOUSEEVENTF_ABSOLUTE, ax, ay, 0, 0) }
}

pub fn mouse_down(button: &str) {
    let flag = match button {
        "right" => MOUSEEVENTF_RIGHTDOWN,
        "middle" => MOUSEEVENTF_MIDDLEDOWN,
        _ => MOUSEEVENTF_LEFTDOWN,
    };
    unsafe { mouse_event(flag, 0, 0, 0, 0) }
}

pub fn mouse_up(button: &str) {
    let flag = match button {
        "right" => MOUSEEVENTF_RIGHTUP,
        "middle" => MOUSEEVENTF_MIDDLEUP,
        _ => MOUSEEVENTF_LEFTUP,
    };
    unsafe { mouse_event(flag, 0, 0, 0, 0) }
}

pub fn key_down(vk: u32) {
    unsafe { keybd_event(vk as u8, 0, 0, 0) }
}

pub fn key_up(vk: u32) {
    unsafe { keybd_event(vk as u8, 0, KEYEVENTF_KEYUP, 0) }
}

/// Человекочитаемое имя клавиши по её VK-коду.
pub fn vk_label(vk: u32) -> String {
    let name = match vk {
        0x08 => "Backspace".to_string(),
        0x09 => "Tab".to_string(),
        0x0D => "Enter".to_string(),
        0x10 => "Shift".to_string(),
        0x11 => "Ctrl".to_string(),
        0x12 => "Alt".to_string(),
        0x1B => "Esc".to_string(),
        0x20 => "Space".to_string(),
        0x21 => "PageUp".to_string(),
        0x22 => "PageDown".to_string(),
        0x23 => "End".to_string(),
        0x24 => "Home".to_string(),
        0x25 => "←".to_string(),
        0x26 => "↑".to_string(),
        0x27 => "→".to_string(),
        0x28 => "↓".to_string(),
        0x2D => "Insert".to_string(),
        0x2E => "Delete".to_string(),
        0x5B => "Win".to_string(),
        0x5C => "Win".to_string(),
        0x90 => "NumLock".to_string(),
        0x14 => "CapsLock".to_string(),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        v if (0x30..=0x39).contains(&v) => ((v as u8) as char).to_string(),
        v if (0x41..=0x5A).contains(&v) => ((v as u8) as char).to_string(),
        v if (0x60..=0x69).contains(&v) => format!("Num{}", v - 0x60),
        _ => format!("VK {vk}"),
    };
    name
}

/// VK по `event.code` из браузера.
pub fn vk_from_code(code: &str) -> Option<u32> {
    let vk = match code {
        "Escape" => 0x1B,
        "Tab" => 0x09,
        "Space" => 0x20,
        "Enter" | "NumpadEnter" => 0x0D,
        "Backspace" => 0x08,
        "ArrowLeft" => 0x25,
        "ArrowUp" => 0x26,
        "ArrowRight" => 0x27,
        "ArrowDown" => 0x28,
        "Insert" => 0x2D,
        "Delete" => 0x2E,
        "Home" => 0x24,
        "End" => 0x23,
        "PageUp" => 0x21,
        "PageDown" => 0x22,
        "ShiftLeft" | "ShiftRight" => 0x10,
        "ControlLeft" | "ControlRight" => 0x11,
        "AltLeft" | "AltRight" => 0x12,
        "MetaLeft" | "MetaRight" => 0x5B,
        "CapsLock" => 0x14,
        "F1" => 0x70,
        "F2" => 0x71,
        "F3" => 0x72,
        "F4" => 0x73,
        "F5" => 0x74,
        "F6" => 0x75,
        "F7" => 0x76,
        "F8" => 0x77,
        "F9" => 0x78,
        "F10" => 0x79,
        "F11" => 0x7A,
        "F12" => 0x7B,
        "Minus" => 0xBD,
        "Equal" => 0xBB,
        "BracketLeft" => 0xDB,
        "BracketRight" => 0xDD,
        "Backslash" => 0xDC,
        "Semicolon" => 0xBA,
        "Quote" => 0xDE,
        "Comma" => 0xBC,
        "Period" => 0xBE,
        "Slash" => 0xBF,
        "Backquote" => 0xC0,
        _ => {
            if let Some(rest) = code.strip_prefix("Key") {
                if rest.len() == 1 {
                    return rest.bytes().next().map(|b| b as u32);
                }
            }
            if let Some(rest) = code.strip_prefix("Digit") {
                if rest.len() == 1 {
                    return rest.bytes().next().map(|b| b as u32);
                }
            }
            if let Some(rest) = code.strip_prefix("Numpad") {
                return match rest {
                    "0" => Some(0x60),
                    "1" => Some(0x61),
                    "2" => Some(0x62),
                    "3" => Some(0x63),
                    "4" => Some(0x64),
                    "5" => Some(0x65),
                    "6" => Some(0x66),
                    "7" => Some(0x67),
                    "8" => Some(0x68),
                    "9" => Some(0x69),
                    "Add" => Some(0x6B),
                    "Subtract" => Some(0x6D),
                    "Multiply" => Some(0x6A),
                    "Divide" => Some(0x6F),
                    "Decimal" => Some(0x6E),
                    _ => None,
                };
            }
            return None;
        }
    };
    Some(vk)
}
