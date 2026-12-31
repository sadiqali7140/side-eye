//! Listens to Windows on its own thread and tells the tracker what is in front.
use crate::apps::{self, Ident};
use crate::clock;
use crate::sys::*;
use crate::tracker::Tracker;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::RemoteDesktop::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub struct Shared { pub tracker: Arc<Mutex<Tracker>>, pub sites: AtomicBool, pub dead: AtomicBool, thread: AtomicU32 }
impl Shared {
    pub fn new(tracker: Arc<Mutex<Tracker>>, sites: bool) -> Arc<Self> { Arc::new(Shared { tracker, sites: AtomicBool::new(sites), dead: AtomicBool::new(false), thread: AtomicU32::new(0) }) }
    fn with<R>(&self, f: impl FnOnce(&mut Tracker, i64, i64) -> R) -> R { let now = clock::now(); f(&mut self.tracker.lock().unwrap_or_else(|e| e.into_inner()), now, now - idle()) }
    /// Brings saved time up to this second.
    pub fn flush(&self) { self.with(|t, now, input| { t.tick(now, input); t.save(now) }) }
    pub fn stop(&self) { self.with(|t, now, input| t.stop(now, input)); }
    /// Reads the front window again, after Track websites changed.
    pub fn nudge(&self) { let id = self.thread.load(Relaxed); if id != 0 { unsafe { PostThreadMessageW(id, WM_APP, 0, 0) }; } }

    /// Runs the recorder; it may fall over once and be picked up again.
    pub fn start(self: &Arc<Self>) {
        let me = self.clone();
        let _ = std::thread::Builder::new().name("recorder".into()).stack_size(512 * 1024).spawn(move || {
            for turn in 0..2 {
                let again = me.clone();
                if std::panic::catch_unwind(move || listen(again)).is_ok() { return }
                note(if turn == 0 { "recorder-restarted" } else { "recorder-stopped" });
            }
            me.dead.store(true, Relaxed);
        });
    }
}

struct Here { shared: Arc<Shared>, names: HashMap<String, String>, locked: bool }
thread_local!(static HERE: RefCell<Option<Here>> = const { RefCell::new(None) });
fn here(f: impl FnOnce(&mut Here)) { HERE.with(|h| if let Ok(mut h) = h.try_borrow_mut() { if let Some(h) = h.as_mut() { f(h) } }) }

fn listen(shared: Arc<Shared>) {
    shared.thread.store(unsafe { GetCurrentThreadId() }, Relaxed);
    HERE.with(|h| *h.borrow_mut() = Some(Here { shared, names: HashMap::new(), locked: false }));
    register("side-eye-recorder", Some(proc));
    unsafe {
        // a real hidden window: message-only ones are not told about sleep or shutdown
        let hwnd = CreateWindowExW(0, wide("side-eye-recorder").as_ptr(), std::ptr::null(), WS_POPUP, 0, 0, 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), instance(), std::ptr::null());
        WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        let flags = WINEVENT_OUTOFCONTEXT;
        let hooks = [SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, std::ptr::null_mut(), Some(changed), 0, 0, flags), SetWinEventHook(EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE, std::ptr::null_mut(), Some(changed), 0, 0, flags)];
        SetTimer(hwnd, 1, 5000, None);
        here(|h| h.look());
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {
            if m.hwnd.is_null() && m.message == WM_APP { here(|h| h.look()); continue }
            DispatchMessageW(&m);
        }
        for h in hooks { UnhookWinEvent(h); }
        WTSUnRegisterSessionNotification(hwnd); DestroyWindow(hwnd);
    }
}

unsafe extern "system" fn changed(_: HWINEVENTHOOK, event: u32, hwnd: HWND, object: i32, child: i32, _: u32, _: u32) {
    if event == EVENT_OBJECT_NAMECHANGE && (object != OBJID_WINDOW || child != 0 || hwnd != unsafe { GetForegroundWindow() }) { return }
    here(|h| h.look());
}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => here(|h| h.look()),
        WM_WTSSESSION_CHANGE => match w as u32 { WTS_SESSION_LOCK | WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT => here(|h| { h.locked = true; h.shared.stop() }), WTS_SESSION_UNLOCK | WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT => here(|h| { h.locked = false; h.look() }), _ => {} },
        WM_POWERBROADCAST => match w as u32 { PBT_APMSUSPEND => here(|h| h.shared.stop()), PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => here(|h| h.look()), _ => {} },
        WM_ENDSESSION if w != 0 => here(|h| { h.locked = true; h.shared.stop() }),
        WM_QUERYENDSESSION => return 1,
        _ => return unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
    if msg == WM_POWERBROADCAST { 1 } else { 0 }
}

impl Here {
    fn look(&mut self) {
        if self.locked { return }
        let who = self.front();
        self.shared.with(|t, now, input| t.focus(who, now, input));
    }
    /// None for the desktop, the taskbar, Start, and Side-eye itself.
    fn front(&mut self) -> Option<Ident> { self.who(unsafe { GetForegroundWindow() }) }
    fn who(&mut self, hwnd: HWND) -> Option<Ident> {
        unsafe {
            if hwnd.is_null() { return None }
            let mut b = [0u16; 256];
            GetClassNameW(hwnd, b.as_mut_ptr(), 256);
            let class = narrow(&b);
            if matches!(class.as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Progman" | "WorkerW" | "NotifyIconOverflowWindow" | "TopLevelWindowForOverflowXamlIsland" | "XamlExplorerHostIslandWindow" | "ForegroundStaging" | "MultitaskingViewFrame" | "Windows.UI.Core.CoreWindow" | "#32768") && !self.is_store_app(hwnd, &class) { return None }
            let mut pid = 0u32; GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == 0 || pid == GetCurrentProcessId() { return None }
            let mut path = path_of(pid)?;
            // apps from the Microsoft Store sit inside a shared host; the real one owns a window within it
            if stem(&path) == "applicationframehost" {
                let mut found = (pid, 0u32);
                EnumChildWindows(hwnd, Some(inner), &mut found as *mut _ as LPARAM);
                if found.1 == 0 { return None }
                path = path_of(found.1)?;
            }
            let exe = stem(&path);
            if matches!(exe.as_str(), "lockapp" | "logonui" | "searchhost" | "searchapp" | "startmenuexperiencehost" | "shellexperiencehost" | "shellhost" | "textinputhost" | "consent" | "side-eye") { return None }
            let described = self.names.entry(path).or_insert_with_key(|p| describe(p)).clone();
            // with Track websites off, titles are not even read
            let title = (self.shared.sites.load(Relaxed) && apps::is_browser(&exe)).then(|| { let mut t = [0u16; 512]; GetWindowTextW(hwnd, t.as_mut_ptr(), 512); narrow(&t) });
            Some(apps::identify(&exe, &described, title.as_deref()))
        }
    }
    unsafe fn is_store_app(&self, hwnd: HWND, class: &str) -> bool {
        if class != "Windows.UI.Core.CoreWindow" { return false }
        let mut pid = 0; unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        path_of(pid).is_some_and(|p| !p.to_lowercase().contains("\\systemapps\\"))
    }
}
unsafe extern "system" fn inner(child: HWND, l: LPARAM) -> i32 {
    let found = unsafe { &mut *(l as *mut (u32, u32)) };
    let mut pid = 0; unsafe { GetWindowThreadProcessId(child, &mut pid) };
    if pid != 0 && pid != found.0 { found.1 = pid; return 0 }
    1
}
fn path_of(pid: u32) -> Option<String> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() { return None }
        let (mut b, mut n) = ([0u16; 1024], 1024u32);
        let ok = QueryFullProcessImageNameW(p, 0, b.as_mut_ptr(), &mut n);
        CloseHandle(p);
        (ok != 0).then(|| String::from_utf16_lossy(&b[..n as usize]))
    }
}
fn stem(path: &str) -> String { let f = path.rsplit('\\').next().unwrap_or(path).to_lowercase(); f.strip_suffix(".exe").map(Into::into).unwrap_or(f) }
/// The name a program file gives itself.
fn describe(path: &str) -> String {
    unsafe {
        let p = wide(path);
        let n = GetFileVersionInfoSizeW(p.as_ptr(), std::ptr::null_mut());
        if n == 0 { return String::new() }
        let mut data = vec![0u8; n as usize];
        if GetFileVersionInfoW(p.as_ptr(), 0, n, data.as_mut_ptr() as _) == 0 { return String::new() }
        let (mut at, mut len) = (std::ptr::null_mut(), 0u32);
        let mut langs = vec![];
        if VerQueryValueW(data.as_ptr() as _, wide("\\VarFileInfo\\Translation").as_ptr(), &mut at, &mut len) != 0 && len >= 4 { let l = std::slice::from_raw_parts(at as *const u16, 2); langs.push(format!("{:04x}{:04x}", l[0], l[1])) }
        langs.extend(["040904b0".into(), "040904e4".into(), "000004b0".into()]);
        for lang in langs { for key in ["FileDescription", "ProductName"] {
            if VerQueryValueW(data.as_ptr() as _, wide(&format!("\\StringFileInfo\\{lang}\\{key}")).as_ptr(), &mut at, &mut len) != 0 && len > 1 {
                let s = narrow(std::slice::from_raw_parts(at as *const u16, len as usize)).trim().to_string();
                if !s.is_empty() && !s.to_lowercase().ends_with(".dll") { return s }
            }
        } }
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tracker::Limits;
    /// Names every window open right now: SIDE_EYE_LOOK=1 cargo test open_windows -- --nocapture
    #[test]
    fn open_windows() {
        if std::env::var_os("SIDE_EYE_LOOK").is_none() { return }
        unsafe extern "system" fn each(h: HWND, l: LPARAM) -> i32 { unsafe { if IsWindowVisible(h) != 0 && GetWindowTextLengthW(h) > 0 { (*(l as *mut Vec<HWND>)).push(h) } } 1 }
        let mut all: Vec<HWND> = vec![];
        unsafe { EnumWindows(Some(each), &mut all as *mut _ as LPARAM) };
        let t = Arc::new(Mutex::new(Tracker::new(None, Limits { idle: 300, video: 3600, start_hour: 4 }, 0)));
        let mut h = Here { shared: Shared::new(t, true), names: HashMap::new(), locked: false };
        for w in all { println!("window: {:?}", h.who(w).map(|i| (i.name, i.kind, i.video, i.site, i.private))) }
    }
}
