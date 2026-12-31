//! Which app or site is in front. Pure text matching; the page title never leaves this file.
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Ident {
    /// Lower-case name. A site and its desktop app share it, so Figma is Figma.
    pub key: String,
    pub name: String,
    pub kind: String,
    pub video: bool,
    /// Known only because a page title was read.
    pub site: bool,
    pub private: bool,
}
struct Entry { name: &'static str, kind: &'static str, video: bool }
struct Catalog { entries: Vec<Entry>, exe: HashMap<&'static str, usize>, last: HashMap<&'static str, usize>, first: HashMap<&'static str, usize> }

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    let mut c = Catalog { entries: vec![], exe: HashMap::new(), last: HashMap::new(), first: HashMap::new() };
    for row in include_str!("../data/apps.txt").lines().filter(|r| !r.starts_with('#') && !r.trim().is_empty()) {
        let f: Vec<&str> = row.split('|').map(str::trim).collect();
        let n = c.entries.len();
        c.entries.push(Entry { name: f[0], kind: f[1], video: f[2] == "video" });
        for e in f[3].split(',').map(str::trim).filter(|s| !s.is_empty()) { c.exe.insert(e, n); }
        for t in f[4].split(',').map(str::trim).filter(|s| !s.is_empty()) {
            match t.strip_prefix('^') { Some(t) => c.first.insert(t, n), None => c.last.insert(t, n) };
        }
    }
    c
});

const BROWSERS: [&str; 9] = ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc", "zen", "chromium"];
pub fn is_browser(exe: &str) -> bool { BROWSERS.contains(&exe) }

fn ident(n: usize, site: bool) -> Ident {
    let e = &CATALOG.entries[n];
    Ident { key: e.name.to_lowercase(), name: e.name.into(), kind: e.kind.into(), video: e.video, site, private: false }
}

/// `exe` is the program file without its ending, in lower case. `described` is the name the file gives itself.
pub fn identify(exe: &str, described: &str, title: Option<&str>) -> Ident {
    let mut app = CATALOG.exe.get(exe).map(|n| ident(*n, false)).unwrap_or_else(|| {
        let name = tidy(if described.trim().is_empty() { exe } else { described });
        Ident { key: name.to_lowercase(), name, ..Default::default() }
    });
    let Some(title) = title.filter(|_| is_browser(exe)) else { return app };
    let (page, private) = strip_browser(title);
    app.private = private;
    if private { return app }
    // Edge puts the profile's name last, and people name those themselves
    let without = (exe == "msedge").then(|| page.rsplit_once(" - ").map(|p| p.0)).flatten();
    site(&page).or_else(|| without.and_then(site)).unwrap_or(app)
}

/// Whether a browser window says it is private. Works with Track websites off too.
pub fn says_private(title: &str) -> bool {
    let t = title.to_lowercase();
    ["[inprivate]", "(incognito)", "(inprivate)", "(private)", "private browsing", "new incognito tab", "new inprivate tab", "new private tab"].iter().any(|w| t.contains(w))
}

fn strip_browser(title: &str) -> (String, bool) {
    let clean: String = title.chars().filter(|c| !matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{feff}')).collect();
    let private = says_private(&clean);
    let mut page = clean.as_str();
    for end in [" - Google Chrome", " - Microsoft Edge", " \u{2014} Mozilla Firefox", " - Mozilla Firefox", " - Brave", " - Opera", " - Vivaldi", " \u{2014} Zen Browser", " - Chromium"] {
        if let Some(i) = page.rfind(end) { page = &page[..i]; break }
    }
    // Edge adds its profile and a count of tabs: "Page and 3 more pages - Personal"
    if let Some(i) = page.find(" more page") {
        if let Some(j) = page[..i].rfind(" and ") { page = &page[..j] }
    }
    (page.trim().to_string(), private)
}

fn site(page: &str) -> Option<Ident> {
    // "(3) WhatsApp"
    let page = match page.strip_prefix('(').and_then(|r| r.split_once(") ")) { Some((n, rest)) if n.chars().all(|c| c.is_ascii_digit() || c == '+') => rest, _ => page };
    let low = page.to_lowercase();
    let mut parts = vec![low.as_str()];
    for sep in [" - ", " \u{2013} ", " \u{2014} ", " | ", " \u{b7} ", " \u{2022} ", ": ", " / ", " : "] {
        parts = parts.into_iter().flat_map(|p| p.split(sep)).collect();
    }
    let (first, last) = (parts.first()?.trim(), parts.last()?.trim());
    if last.starts_with("r/") && !last.contains(' ') { return CATALOG.last.get("reddit").map(|n| ident(*n, true)) }
    CATALOG.last.get(last).or_else(|| CATALOG.first.get(first)).map(|n| ident(*n, true))
}

/// "notepad++.exe" and "FooBar Application" both need a little help.
fn tidy(name: &str) -> String {
    let n = name.trim().trim_end_matches(".exe").trim_end_matches(".EXE").replace(['\u{ae}', '\u{2122}'], "");
    let n: String = n.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut c = n.chars();
    match c.next() { Some(f) => f.to_uppercase().collect::<String>() + c.as_str(), None => "Unknown app".into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn web(exe: &str, t: &str) -> String { identify(exe, "", Some(t)).name }
    #[test]
    fn sites_by_title() {
        for (t, want) in [
            ("Cats being cats - YouTube - Google Chrome", "YouTube"), ("(12) Cats - YouTube - Google Chrome", "YouTube"), ("Inbox (3) - me@home.com - Gmail - Google Chrome", "Gmail"),
            ("Landing page \u{2013} Figma - Google Chrome", "Figma"), ("How is this legal? : r/cats - Google Chrome", "Reddit"), ("(2) Discord | #general | Friends - Google Chrome", "Discord"),
            ("Figma tutorial - YouTube - Google Chrome", "YouTube"), ("figma - Google Search - Google Chrome", "Google Search"), ("Home / X - Google Chrome", "X"),
            ("Why Amazon failed - A blog - Google Chrome", "Chrome"), ("New Tab - Google Chrome", "Chrome"), ("", "Chrome"),
        ] { assert_eq!(web("chrome", t), want, "{t}"); }
        assert_eq!(web("msedge", "Cats - YouTube and 3 more pages - Personal - Microsoft\u{200b} Edge"), "YouTube");
        assert_eq!(web("msedge", "Cats - YouTube - Sam and Alex - Microsoft\u{200b} Edge"), "YouTube");
        assert_eq!(web("msedge", "Bread - Profile 1 - Microsoft\u{200b} Edge"), "Edge");
        assert_eq!(web("msedge", "Cats - YouTube - Personal - Microsoft\u{200b} Edge"), "YouTube");
        assert_eq!(web("firefox", "Cats - YouTube \u{2014} Mozilla Firefox"), "YouTube");
    }
    #[test]
    fn private_windows_stay_the_browser() {
        for (e, t, n) in [("msedge", "YouTube - [InPrivate] - Microsoft\u{200b} Edge", "Edge"), ("firefox", "YouTube \u{2014} Mozilla Firefox Private Browsing", "Firefox"), ("chrome", "New Incognito Tab - Google Chrome", "Chrome")] {
            let i = identify(e, "", Some(t));
            assert!(i.private && !i.site && i.name == n, "{t}");
        }
    }
    #[test]
    fn apps_by_file() {
        assert_eq!(identify("figma", "Figma", None).key, web("chrome", "X - Figma - Google Chrome").to_lowercase());
        assert_eq!(identify("obs64", "OBS Studio", None).name, "OBS Studio");
        assert_eq!(identify("whatever", "", None).name, "Whatever");
        assert_eq!(identify("windowsterminal", "x", Some("Claude")).name, "Windows Terminal");
        assert_eq!(identify("chrome", "", None).name, "Chrome");
    }
}
