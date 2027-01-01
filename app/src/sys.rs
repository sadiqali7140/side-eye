//! Small questions for Windows.
use std::ffi::c_void;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const SURFACE_CLASS: &str = "side-eye-surface";
/// Names this copy to Windows. One with its own data file is a separate Side-eye and does not answer for the real one.
pub fn hub() -> String {
    match std::env::var("SIDE_EYE_DATA") { Ok(p) => format!("side-eye-hub-{:08x}", p.bytes().fold(0x811c9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x01000193))), Err(_) => "side-eye-hub".into() }
}
const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
pub fn narrow(b: &[u16]) -> String { String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]) }
pub fn instance() -> HINSTANCE { unsafe { GetModuleHandleW(std::ptr::null()) } }
/// Seconds since the last key press or pointer movement, anywhere.
pub fn idle() -> i64 {
    let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe { if GetLastInputInfo(&mut i) == 0 { return 0 } (GetTickCount().wrapping_sub(i.dwTime) / 1000) as i64 }
}
pub fn register(class: &str, proc: WNDPROC) {
    let name = wide(class);
    unsafe { let mut c: WNDCLASSW = std::mem::zeroed(); c.lpfnWndProc = proc; c.hInstance = instance(); c.lpszClassName = name.as_ptr(); RegisterClassW(&c); }
}
pub fn cursor() -> POINT { let mut p = POINT { x: 0, y: 0 }; unsafe { GetCursorPos(&mut p) }; p }
/// The part of the screen windows may use, and its scale, for the screen this point is on.
pub fn screen(at: POINT) -> (RECT, f32) {
    unsafe {
        let m = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
        let mut i: MONITORINFO = std::mem::zeroed(); i.cbSize = size_of::<MONITORINFO>() as u32; GetMonitorInfoW(m, &mut i);
        let (mut x, mut y) = (96, 96); GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        (i.rcWork, x as f32 / 96.)
    }
}
pub fn still() -> bool { let mut on: i32 = 1; unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on as *mut i32 as *mut c_void, 0) }; on == 0 }
pub fn light_taskbar() -> bool {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize").as_ptr(), wide("SystemUsesLightTheme").as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), &mut v as *mut u32 as *mut c_void, &mut n) };
    v == 1
}
pub fn starts_with_windows() -> bool { unsafe { RegGetValueW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), wide("Side-eye").as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) == ERROR_SUCCESS } }
pub fn start_with_windows(on: bool) -> bool {
    let name = wide("Side-eye");
    unsafe {
        if !on { let r = RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), name.as_ptr()); return r == ERROR_SUCCESS || r == ERROR_FILE_NOT_FOUND }
        let Ok(me) = std::env::current_exe() else { return false };
        let v = wide(&format!("\"{}\" --quiet", me.display()));
        RegSetKeyValueW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), name.as_ptr(), REG_SZ, v.as_ptr() as *const c_void, (v.len() * 2) as u32) == ERROR_SUCCESS
    }
}
/// An update from inside the app does not go through the installer, so Windows' list of apps is told here.
pub fn show_version(v: &str) {
    let key = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Side-eye_is1");
    let (mut home, mut n) = ([0u16; 1024], 2048u32);
    unsafe {
        if RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), wide("InstallLocation").as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), home.as_mut_ptr() as *mut c_void, &mut n) != ERROR_SUCCESS { return }
        // another copy, run from somewhere else, has no say in it
        let here = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_string_lossy().to_lowercase()));
        if here.as_deref() != Some(narrow(&home).trim_end_matches('\\').to_lowercase().as_str()) { return }
        let v = wide(v);
        RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), wide("DisplayVersion").as_ptr(), REG_SZ, v.as_ptr() as *const c_void, (v.len() * 2) as u32);
    }
}
/// Times and codes only. Never a name, a title or a path.
pub fn note(code: &str) {
    use std::io::Write;
    let path = crate::store::default_path().with_file_name("side-eye.log");
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 65536) { let _ = std::fs::remove_file(&path); }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) { let _ = writeln!(f, "{} {code}", crate::clock::local(crate::clock::now()).format("%Y-%m-%d %H:%M:%S")); }
}
