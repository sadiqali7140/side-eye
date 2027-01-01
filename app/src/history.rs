//! What Settings can do with the history file: show it, or save a copy people can read.
use crate::{clock, store, sys};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use windows_sys::Win32::UI::Controls::Dialogs::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};

/// Opens its folder with the file selected.
pub fn show(path: &Path) { let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", path.display())).spawn(); }

/// Asks where, on a thread of its own so that recording and the eye go on, then shows what was saved.
pub fn save_copy() {
    let _ = std::thread::Builder::new().name("copy".into()).spawn(|| {
        let Some(to) = ask() else { return };
        let done = store::Store::open(&store::default_path()).ok().and_then(|s| s.sessions(i32::MIN, i32::MAX).ok()).is_some_and(|v| std::fs::write(&to, table(&v)).is_ok());
        if done { return show(&to) }
        sys::note("copy-failed");
        unsafe { MessageBoxW(std::ptr::null_mut(), sys::wide("The copy wasn\u{2019}t saved. Your history is still safe in Side-eye. Try another folder.").as_ptr(), sys::wide("Side-eye").as_ptr(), MB_OK | MB_ICONERROR) };
    });
}
fn ask() -> Option<PathBuf> {
    let mut file = [0u16; 1024];
    for (to, c) in file.iter_mut().zip(format!("Side-eye history {}.csv", clock::local(clock::now()).format("%Y-%m-%d")).encode_utf16()) { *to = c }
    let (kinds, title, ext) = (sys::wide("Spreadsheet (CSV)\0*.csv\0"), sys::wide("Save a copy anyone can read"), sys::wide("csv"));
    let mut o: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    o.lStructSize = size_of::<OPENFILENAMEW>() as u32; o.lpstrFilter = kinds.as_ptr(); o.lpstrFile = file.as_mut_ptr(); o.nMaxFile = file.len() as u32; o.lpstrTitle = title.as_ptr(); o.lpstrDefExt = ext.as_ptr();
    o.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_HIDEREADONLY;
    (unsafe { GetSaveFileNameW(&mut o) } != 0).then(|| sys::narrow(&file).into())
}

fn table(v: &[store::Session]) -> String {
    // the mark at the start tells Excel the text is UTF-8
    let mut out = String::from("\u{feff}Start,End,Minutes,Name,Type,Website,Private window\r\n");
    let when = |t| clock::local(t).format("%Y-%m-%d %H:%M:%S");
    let yes = |b| if b { "yes" } else { "" };
    for s in v { out += &format!("{},{},{:.1},{},{},{},{}\r\n", when(s.start), when(s.end), (s.end - s.start) as f64 / 60., cell(&s.name), cell(&s.kind), yes(s.site), yes(s.private)) }
    out
}
/// Quoted, and never something a spreadsheet would run as a formula.
fn cell(s: &str) -> String { format!("\"{}{}\"", if s.starts_with(['=', '+', '-', '@', '\t', '\r']) { "'" } else { "" }, s.replace('"', "\"\"")) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_copy_is_plain_and_harmless() {
        let s = |name: &str| store::Session { key: "k".into(), name: name.into(), kind: "chat".into(), video: false, start: 1_800_000_000, end: 1_800_000_090, day: 1, visit: true, private: false, site: true };
        let t = table(&[s("Slack"), s("=cmd|' /C calc'!A0"), s("a \"b\", c")]);
        let l: Vec<_> = t.lines().collect();
        assert_eq!(l.len(), 4);
        assert!(l[1].ends_with(",1.5,\"Slack\",\"chat\",yes,"), "{}", l[1]);
        assert!(l[2].contains("\"'=cmd|"), "{}", l[2]); assert!(l[3].contains("\"a \"\"b\"\", c\""), "{}", l[3]);
    }
}
