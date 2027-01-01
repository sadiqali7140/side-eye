//! New versions, fetched from the project's GitHub releases.
//!
//! Each release holds `side-eye.exe` and `latest.txt`, one line with its version and the exe's SHA-256.
//! A newer exe is downloaded, checked, and put in place when nobody is looking. If it cannot start, the old one comes back.
use crate::{store, sys};
use semver::Version;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering::Relaxed}};
use std::time::{Duration, Instant};
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// Sent to the hub window when there is something new to show.
pub const UPDATE_NEWS: u32 = WM_APP + 3;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Only copies built by the release pipeline replace themselves; one built by hand stays as it is.
const RELEASED: bool = option_env!("SIDE_EYE_RELEASE").is_some();
/// The pipeline's own test builds read from a folder on the same PC.
const FROM: &str = match option_env!("SIDE_EYE_UPDATE_URL") { Some(u) => u, None => "https://github.com/sadiqali7140/side-eye/releases" };
const EVERY: Duration = Duration::from_secs(6 * 3600);
const AGAIN: Duration = Duration::from_secs(3600);
const LARGEST: usize = 64 << 20;
/// How long the old copy waits to see that the new one stays up.
const TRIAL: Duration = Duration::from_secs(15);
/// The setting that names a version which could not start here.
const SKIP: &str = "skip_update";

#[derive(Clone, Debug, PartialEq)]
pub enum State { Waiting, Checking, Newest, Ready(Version), Failed }

pub struct Updater { state: Mutex<State>, busy: AtomicBool, due: Mutex<Instant> }
impl Updater {
    pub fn new() -> Arc<Self> { Arc::new(Updater { state: Mutex::new(State::Waiting), busy: AtomicBool::new(false), due: Mutex::new(Instant::now()) }) }
    pub fn state(&self) -> State { self.state.lock().unwrap_or_else(|e| e.into_inner()).clone() }
    pub fn put(&self, s: State) { *self.state.lock().unwrap_or_else(|e| e.into_inner()) = s }
    pub fn ready(&self) -> bool { matches!(self.state(), State::Ready(_)) }

    /// The version that is waiting to start.
    pub fn version(&self) -> Option<String> { match self.state() { State::Ready(v) => Some(v.to_string()), _ => None } }

    /// Looks for a newer version on a thread of its own, if it is time to or `now` is asked for.
    pub fn check(self: &Arc<Self>, now: bool, skip: Option<String>, hub: isize) {
        let due = *self.due.lock().unwrap_or_else(|e| e.into_inner());
        if !RELEASED || self.ready() || (!now && Instant::now() < due) || self.busy.swap(true, Relaxed) { return }
        self.put(State::Checking);
        let me = self.clone();
        let started = std::thread::Builder::new().name("update".into()).stack_size(512 * 1024).spawn(move || {
            let (state, wait) = match fetch(skip.as_deref()) { Ok(Some(v)) => (State::Ready(v), EVERY), Ok(None) => (State::Newest, EVERY), Err(e) => { sys::note(&format!("update-{e}")); (State::Failed, AGAIN) } };
            *me.due.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now() + wait;
            me.put(state); me.busy.store(false, Relaxed);
            unsafe { PostMessageW(hub as _, UPDATE_NEWS, 0, 0) };
        });
        if started.is_err() { self.put(State::Failed); self.busy.store(false, Relaxed) }
    }

    /// What Settings says beside the button, and what the button does.
    pub fn says(&self) -> (String, &'static str) { says(RELEASED, &self.state()) }
}
fn says(released: bool, state: &State) -> (String, &'static str) {
    if !released { return ("Built by hand".into(), "") }
    match state {
        State::Waiting => (VERSION.into(), "Check now"),
        State::Checking => ("Checking".into(), ""),
        State::Newest => (format!("{VERSION}, up to date"), "Check now"),
        State::Ready(v) => (format!("{v} is ready"), "Update now"),
        State::Failed => ("Couldn\u{2019}t update".into(), "Try again"),
    }
}

/// `latest.txt`: a version, a space, and 64 hex digits.
fn read_latest(text: &str) -> Option<(Version, String)> {
    let mut w = text.split_whitespace();
    let (v, sum) = (Version::parse(w.next()?).ok()?, w.next()?.to_ascii_lowercase());
    (w.next().is_none() && sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit())).then_some((v, sum))
}
/// Only ever forward, and never back to one that failed here.
fn wanted(latest: &Version, here: &str, skip: Option<&str>) -> bool { Version::parse(here).is_ok_and(|h| *latest > h) && skip != Some(latest.to_string().as_str()) }

/// Not called .exe, so nobody opens the waiting one by hand and ends up with two.
fn beside(exe: &Path, what: &str) -> PathBuf { exe.with_extension(what) }
fn sweep(exe: &Path) {
    let _ = std::fs::remove_file(beside(exe, "old"));
    // what 1.1 and 1.2 called them
    for name in ["old.exe", "new.exe"] { let _ = std::fs::remove_file(beside(exe, name)); }
}

/// Brings a newer version next to this one, checked and ready. None when this is the newest.
fn fetch(skip: Option<&str>) -> Result<Option<Version>, &'static str> {
    let exe = std::env::current_exe().map_err(|_| "where")?;
    sweep(&exe);
    let text = get(&format!("{FROM}/latest/download/latest.txt"), 1024)?;
    let (v, sum) = read_latest(std::str::from_utf8(&text).map_err(|_| "list")?).ok_or("list")?;
    let new = beside(&exe, "new");
    if !wanted(&v, VERSION, skip) { let _ = std::fs::remove_file(&new); return Ok(None) }
    // one that was fetched before the PC was turned off is still good
    if !std::fs::read(&new).is_ok_and(|b| sha256(&b) == sum) {
        let b = get(&format!("{FROM}/download/v{v}/side-eye.exe"), LARGEST)?;
        if sha256(&b) != sum { return Err("sum") }
        std::fs::write(&new, &b).map_err(|_| "write")?;
    }
    if !answers(&new, &v) { let _ = std::fs::remove_file(&new); return Err("answer") }
    Ok(Some(v))
}
/// Starts the new program only to ask its version: it has to run on this PC and be what it says.
fn answers(exe: &Path, v: &Version) -> bool {
    let Ok(mut c) = Command::new(exe).args(["--is", &v.to_string()]).spawn() else { return false };
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end { if let Ok(Some(s)) = c.try_wait() { return s.success() } std::thread::sleep(Duration::from_millis(50)) }
    let _ = c.kill();
    false
}
/// The other side of that question, asked before anything else starts.
pub fn asked() -> Option<i32> {
    let mut a = std::env::args().skip(1);
    (a.next()? == "--is").then(|| if a.next().as_deref() == Some(VERSION) { 0 } else { 1 })
}

/// Swaps the two programs and starts the new one, with its panel `open` when somebody is waiting for it. The caller has already let go of the tray, the data file and the lock.
pub fn hand_over(v: &Version, open: bool) {
    let Ok(exe) = std::env::current_exe() else { return };
    let start = || { let mut c = Command::new(&exe); if !open { c.arg("--quiet"); } c.spawn() };
    let old = beside(&exe, "old");
    if !swap(&exe) { sys::note("update-swap"); let _ = start(); return }
    if start().is_ok_and(stays) { return }
    sys::note("update-undone");
    let bad = beside(&exe, "new");
    if std::fs::rename(&exe, &bad).is_ok() && std::fs::rename(&old, &exe).is_err() { let _ = std::fs::rename(&bad, &exe); }
    let _ = std::fs::remove_file(&bad);
    if let Ok(s) = store::Store::open(&store::default_path()) { let _ = s.set(SKIP, &v.to_string()); }
    let _ = start();
}
pub fn skipped(s: &store::Store) -> Option<String> { s.get(SKIP) }
/// Windows lets a running program be renamed, though not overwritten.
fn swap(exe: &Path) -> bool {
    let (new, old) = (beside(exe, "new"), beside(exe, "old"));
    if !new.exists() { return false }
    sweep(exe);
    if std::fs::rename(exe, &old).is_err() { return false }
    if std::fs::rename(&new, exe).is_ok() { return true }
    let _ = std::fs::rename(&old, exe);
    false
}
/// Quitting it by hand in the meantime is not a failure.
fn stays(mut c: Child) -> bool {
    let end = Instant::now() + TRIAL;
    while Instant::now() < end { match c.try_wait() { Ok(None) => std::thread::sleep(Duration::from_millis(200)), Ok(Some(s)) => return s.success(), Err(_) => return true } }
    true
}

fn sha256(b: &[u8]) -> String {
    let mut out = [0u8; 32];
    if unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, std::ptr::null(), 0, b.as_ptr(), b.len() as u32, out.as_mut_ptr(), 32) } != 0 { return String::new() }
    crate::seal::hex(&out)
}

struct Net(*mut std::ffi::c_void);
impl Net { fn new(h: *mut std::ffi::c_void) -> Result<Net, &'static str> { if h.is_null() { Err("net") } else { Ok(Net(h)) } } }
impl Drop for Net { fn drop(&mut self) { unsafe { WinHttpCloseHandle(self.0) }; } }
/// One download through Windows, which brings its own certificates, proxy settings and redirects (never from https to http).
fn get(url: &str, most: usize) -> Result<Vec<u8>, &'static str> {
    let (rest, secure) = match url.strip_prefix("https://") { Some(r) => (r, true), None => (url.strip_prefix("http://").ok_or("url")?, false) };
    let (host, path) = rest.split_once('/').ok_or("url")?;
    let (host, port) = match host.split_once(':') { Some((h, p)) => (h, p.parse().map_err(|_| "url")?), None => (host, if secure { 443 } else { 80 }) };
    unsafe {
        let s = Net::new(WinHttpOpen(sys::wide("Side-eye").as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, std::ptr::null(), std::ptr::null(), 0))?;
        let c = Net::new(WinHttpConnect(s.0, sys::wide(host).as_ptr(), port, 0))?;
        let r = Net::new(WinHttpOpenRequest(c.0, sys::wide("GET").as_ptr(), sys::wide(&format!("/{path}")).as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), if secure { WINHTTP_FLAG_SECURE } else { 0 } | WINHTTP_FLAG_REFRESH))?;
        if WinHttpSendRequest(r.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(r.0, std::ptr::null_mut()) == 0 { return Err("offline") }
        let (mut code, mut n) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, std::ptr::null(), &mut code as *mut u32 as _, &mut n, std::ptr::null_mut());
        if code != 200 { return Err("status") }
        let (mut all, mut part) = (vec![], vec![0u8; 32 * 1024]);
        loop {
            let mut got = 0;
            if WinHttpReadData(r.0, part.as_mut_ptr() as _, part.len() as u32, &mut got) == 0 { return Err("cut") }
            if got == 0 { return Ok(all) }
            all.extend_from_slice(&part[..got as usize]);
            if all.len() > most { return Err("size") }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn v(s: &str) -> Version { Version::parse(s).unwrap() }
    #[test]
    fn only_goes_forward() {
        for (latest, here, yes) in [("1.2.0", "1.1.9", true), ("1.10.0", "1.9.0", true), ("2.0.0", "1.9.9", true), ("1.1.0", "1.1.0", false), ("1.0.9", "1.1.0", false), ("1.2.0", "1.2.0-beta.1", true), ("1.2.0-beta.1", "1.2.0", false)] {
            assert_eq!(wanted(&v(latest), here, None), yes, "{here} to {latest}");
        }
        assert!(!wanted(&v("1.2.0"), "1.1.0", Some("1.2.0")), "one that failed here is left alone");
        assert!(wanted(&v("1.2.1"), "1.1.0", Some("1.2.0")), "until the next one");
        v(VERSION);
    }
    #[test]
    fn reads_only_a_whole_list() {
        let sum = "AB".repeat(32);
        assert_eq!(read_latest(&format!("1.2.3 {sum}\r\n")), Some((v("1.2.3"), "ab".repeat(32))));
        for bad in [String::new(), "1.2.3".into(), format!("1.2 {sum}"), format!("1.2.3 {}", &sum[1..]), format!("1.2.3 {}", "zz".repeat(32)), format!("1.2.3 {sum} more"), "<html>Not Found</html>".into()] { assert_eq!(read_latest(&bad), None, "{bad}") }
    }
    #[test]
    fn sums_like_everyone_else() { assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad") }
    #[test]
    fn swaps_whole_or_not_at_all() {
        let dir = std::env::temp_dir().join(format!("side-eye-swap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("side-eye.exe");
        std::fs::write(&exe, "one").unwrap();
        assert!(!swap(&exe)); assert_eq!(std::fs::read_to_string(&exe).unwrap(), "one");
        std::fs::write(beside(&exe, "new"), "two").unwrap(); std::fs::write(beside(&exe, "old"), "zero").unwrap();
        assert!(swap(&exe));
        assert_eq!((std::fs::read_to_string(&exe).unwrap().as_str(), std::fs::read_to_string(dir.join("side-eye.old")).unwrap().as_str()), ("two", "one"));
        assert!(!beside(&exe, "new").exists());
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn says_where_it_stands() {
        assert_eq!(says(false, &State::Failed).1, "");
        assert_eq!(says(true, &State::Checking).1, "", "one look at a time");
        assert_eq!(says(true, &State::Newest), (format!("{VERSION}, up to date"), "Check now"));
        assert_eq!(says(true, &State::Ready(v("9.0.0"))), ("9.0.0 is ready".into(), "Update now"));
    }
}
