//! The eye by the clock.
use crate::face::{self, Eye};
use crate::sys::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::HiDpi::GetSystemMetricsForDpi;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const TRAY_MESSAGE: u32 = WM_APP + 1;
const ID: u32 = 1;

pub struct Tray { pub hwnd: HWND, icon: HICON, there: bool, last: Option<(Eye, usize, bool, u32)>, tip: String }
impl Tray {
    pub fn new(hwnd: HWND) -> Self { Tray { hwnd, icon: std::ptr::null_mut(), there: false, last: None, tip: String::new() } }
    fn data(&self) -> NOTIFYICONDATAW {
        let mut d: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        d.cbSize = size_of::<NOTIFYICONDATAW>() as u32; d.hWnd = self.hwnd; d.uID = ID;
        d.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP; d.uCallbackMessage = TRAY_MESSAGE; d.hIcon = self.icon;
        for (to, c) in d.szTip.iter_mut().take(127).zip(self.tip.encode_utf16()) { *to = c }
        d
    }
    /// Draws only when something is different.
    pub fn show(&mut self, eye: Eye, theme: usize, tip: &str) {
        let (_, scale) = screen(POINT { x: 0, y: 0 });
        let size = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, (scale * 96.) as u32) }.max(16) as u32;
        let now = (eye, theme, light_taskbar(), size);
        if self.last == Some(now) && self.there && self.tip == tip { return }
        self.last = Some(now); self.tip = tip.into();
        let old = std::mem::replace(&mut self.icon, make(&face::eye(size, theme, now.2, eye)));
        let mut d = self.data();
        unsafe {
            if !self.there || Shell_NotifyIconW(NIM_MODIFY, &d) == 0 {
                self.there = Shell_NotifyIconW(NIM_ADD, &d) != 0;
                d.Anonymous.uVersion = NOTIFYICON_VERSION_4; Shell_NotifyIconW(NIM_SETVERSION, &d);
            }
            if !old.is_null() { DestroyIcon(old); }
        }
    }
    /// The taskbar started again and has forgotten us.
    pub fn again(&mut self) { self.there = false; self.last = None }
    pub fn place(&self) -> Option<RECT> {
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let mut id: NOTIFYICONIDENTIFIER = unsafe { std::mem::zeroed() };
        id.cbSize = size_of::<NOTIFYICONIDENTIFIER>() as u32; id.hWnd = self.hwnd; id.uID = ID;
        (unsafe { Shell_NotifyIconGetRect(&id, &mut r) } == S_OK && r.right > r.left).then_some(r)
    }
}
impl Drop for Tray { fn drop(&mut self) { unsafe { Shell_NotifyIconW(NIM_DELETE, &self.data()); if !self.icon.is_null() { DestroyIcon(self.icon); } } } }

fn make(p: &tiny_skia::Pixmap) -> HICON {
    let (w, h) = (p.width() as i32, p.height() as i32);
    unsafe {
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
        let mut bits = std::ptr::null_mut();
        let color = CreateDIBSection(std::ptr::null_mut(), &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if color.is_null() { return std::ptr::null_mut() }
        let out = std::slice::from_raw_parts_mut(bits as *mut u32, (w * h) as usize);
        for (o, c) in out.iter_mut().zip(p.pixels()) { let c = c.demultiply(); *o = (c.alpha() as u32) << 24 | (c.red() as u32) << 16 | (c.green() as u32) << 8 | c.blue() as u32 }
        let mask = CreateBitmap(w, h, 1, 1, vec![0u8; ((w + 15) / 16 * 2 * h) as usize].as_ptr() as _);
        let i = CreateIconIndirect(&ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color });
        DeleteObject(color as _); DeleteObject(mask as _);
        i
    }
}
