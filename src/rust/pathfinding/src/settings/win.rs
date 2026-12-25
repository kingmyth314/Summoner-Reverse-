//! The few Win32 calls the settings windows are made of. Positions and sizes are config.c's, for 96 dots per inch; `px` scales them.
use super::ini::z;
use alloc::vec::Vec;
use core::cell::Cell;
use core::ptr::{null, null_mut};
use windows_sys::Win32::Graphics::Gdi::{
    CreateFontIndirectA, EnumDisplaySettingsA, GetObjectA, GetStockObject, DEFAULT_GUI_FONT, DEVMODEA, ENUM_CURRENT_SETTINGS, HFONT, LOGFONTA,
};
use windows_sys::Win32::UI::Controls::{CheckDlgButton, IsDlgButtonChecked};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub use windows_sys::Win32::Foundation::HWND;

/// The windows' one thread owns everything in here.
pub struct OneThread<T>(pub T);
unsafe impl<T> Sync for OneThread<T> {}
impl<T> core::ops::Deref for OneThread<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

static DPI: OneThread<Cell<i32>> = OneThread(Cell::new(96));
static FONT: OneThread<Cell<HFONT>> = OneThread(Cell::new(null_mut()));

pub fn px(v: i32) -> i32 {
    (v * DPI.get() + 48) / 96
}

/// The scale and the font of all windows made from now on.
pub fn set_scale(dpi: i32) {
    unsafe {
        let mut font = GetStockObject(DEFAULT_GUI_FONT);
        if dpi != 96 {
            let mut lf: LOGFONTA = core::mem::zeroed();
            GetObjectA(font, size_of::<LOGFONTA>() as i32, &mut lf as *mut _ as *mut _);
            lf.lfHeight = lf.lfHeight * dpi / 96;
            lf.lfWidth = 0;
            font = CreateFontIndirectA(&lf);
        }
        DPI.set(dpi);
        FONT.set(font);
    }
}

pub fn send(w: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe { SendMessageA(w, msg, wp, lp) }
}

pub fn item(w: HWND, id: i32) -> HWND {
    unsafe { GetDlgItem(w, id) }
}

pub fn control(parent: HWND, class: &[u8], text: &str, id: i32, style: i32, ex: u32, r: [i32; 4]) -> HWND {
    let (class, text) = (z(class), z(text.as_bytes()));
    unsafe {
        let c = CreateWindowExA(ex, class.as_ptr(), text.as_ptr(), WS_CHILD | WS_VISIBLE | style as u32, px(r[0]), px(r[1]), px(r[2]), px(r[3]), parent,
                                id as usize as HMENU, null_mut(), null());
        send(c, WM_SETFONT, FONT.get() as usize, 1);
        c
    }
}

const TAB: i32 = WS_TABSTOP as i32;

pub fn label(w: HWND, text: &str, x: i32, y: i32, width: i32) {
    control(w, b"STATIC", text, 0, 0, 0, [x, y, width, 16]);
}
pub fn button(w: HWND, id: i32, text: &str, x: i32, y: i32, width: i32) {
    control(w, b"BUTTON", text, id, TAB | BS_PUSHBUTTON, 0, [x, y, width, 28]);
}
pub fn check_box(w: HWND, id: i32, text: &str, x: i32, y: i32, width: i32) {
    control(w, b"BUTTON", text, id, TAB | BS_AUTOCHECKBOX, 0, [x, y, width, 20]);
}
pub fn edit(w: HWND, id: i32, x: i32, y: i32, width: i32) {
    control(w, b"EDIT", "", id, TAB | ES_AUTOHSCROLL, WS_EX_CLIENTEDGE, [x, y, width, 22]);
}
/// A drop-down list with its rows.
pub fn list(w: HWND, id: i32, x: i32, y: i32, width: i32, rows: &[&str]) {
    let c = control(w, b"COMBOBOX", "", id, TAB | WS_VSCROLL as i32 | CBS_DROPDOWNLIST, 0, [x, y, width, 240]);
    for r in rows {
        add_row(c, r.as_bytes());
    }
}

pub fn add_row(c: HWND, text: &[u8]) {
    send(c, CB_ADDSTRING, 0, z(text).as_ptr() as isize);
}
pub fn clear_rows(c: HWND) {
    send(c, CB_RESETCONTENT, 0, 0);
}
pub fn select(w: HWND, id: i32, row: usize) {
    send(item(w, id), CB_SETCURSEL, row, 0);
}
/// The selected row (0 when there is none).
pub fn selected(w: HWND, id: i32) -> usize {
    send(item(w, id), CB_GETCURSEL, 0, 0).max(0) as usize
}

pub fn set_text(w: HWND, id: i32, text: &[u8]) {
    unsafe { SetWindowTextA(item(w, id), z(text).as_ptr()) };
}
/// A control's text, cut to `room` - 1 bytes.
pub fn text(w: HWND, id: i32, room: usize) -> Vec<u8> {
    let mut b = alloc::vec![0u8; room];
    let n = unsafe { GetWindowTextA(item(w, id), b.as_mut_ptr(), room as i32) };
    b.truncate(n as usize);
    b
}

pub fn set_checked(w: HWND, id: i32, on: bool) {
    unsafe { CheckDlgButton(w, id, on as u32) };
}
pub fn checked(w: HWND, id: i32) -> bool {
    unsafe { IsDlgButtonChecked(w, id) != 0 }
}

pub fn message(w: HWND, text: &str, title: &str, flags: u32) -> i32 {
    unsafe { MessageBoxA(w, z(text.as_bytes()).as_ptr(), z(title.as_bytes()).as_ptr(), flags) }
}
pub fn warn(w: HWND, text: &str, title: &str) {
    message(w, text, title, MB_OK | MB_ICONWARNING);
}

/// Mode `i` of the primary display (width, height, refresh rate); None after the last.
pub fn display_mode(i: u32) -> Option<(i32, i32, i32)> {
    unsafe {
        let mut dm: DEVMODEA = core::mem::zeroed();
        dm.dmSize = size_of::<DEVMODEA>() as u16;
        (EnumDisplaySettingsA(null(), i, &mut dm) != 0).then_some((dm.dmPelsWidth as i32, dm.dmPelsHeight as i32, dm.dmDisplayFrequency as i32))
    }
}

/// The primary display's size in real pixels (screensize.h DisplayDesktopSize).
pub fn desktop_size() -> (i32, i32) {
    match display_mode(ENUM_CURRENT_SETTINGS) {
        Some((w, h, _)) if w > 0 && h > 0 => (w, h),
        _ => unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) },
    }
}
