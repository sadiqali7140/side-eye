//! Adds saved time up into the numbers on screen.
use crate::clock::{self, Day, Ts};
use crate::store::Session;
use std::collections::HashMap;

/// A gap this short, with no new visit, does not break a stretch.
const JOIN: i64 = 120;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct App { pub key: String, pub name: String, pub kind: String, pub video: bool, pub secs: i64, pub visits: i64, pub longest: i64, pub first: Ts, pub site: bool }

/// Biggest first. `until` cuts the time off, for comparing part of a day.
pub fn by_app(sessions: &[Session], until: Option<Ts>) -> Vec<App> {
    let mut map: HashMap<&str, (App, i64, Ts)> = HashMap::new();
    for s in sessions {
        let end = until.map_or(s.end, |u| s.end.min(u));
        if end <= s.start { continue }
        let (a, run, last) = map.entry(&s.key).or_insert_with(|| (App { key: s.key.clone(), name: s.name.clone(), kind: s.kind.clone(), video: s.video, first: s.start, ..Default::default() }, 0, 0));
        let secs = end - s.start;
        a.secs += secs;
        a.visits += s.visit as i64;
        a.site |= s.site;
        *run = if !s.visit && s.start - *last <= JOIN { *run + secs } else { secs };
        *last = end;
        a.longest = a.longest.max(*run);
    }
    let mut all: Vec<App> = map.into_values().map(|v| v.0).collect();
    // time split at the start of a day has no visit of its own
    all.iter_mut().for_each(|a| a.visits = a.visits.max(1));
    all.sort_by(|a, b| b.secs.cmp(&a.secs).then(a.name.cmp(&b.name)));
    all
}
pub fn total(sessions: &[Session], until: Option<Ts>) -> i64 { sessions.iter().map(|s| (until.map_or(s.end, |u| s.end.min(u)) - s.start).max(0)).sum() }

/// Seconds for each day from `from`, `count` days long.
pub fn by_day(sessions: &[Session], from: Day, count: usize) -> Vec<i64> {
    let mut out = vec![0; count];
    for s in sessions { if let Some(d) = usize::try_from(s.day - from).ok().and_then(|i| out.get_mut(i)) { *d += s.end - s.start } }
    out
}

/// "1h 34m more", "4m less", "the same"
pub fn change(now: i64, was: i64) -> String {
    let d = now / 60 - was / 60;
    if d == 0 { "the same".into() } else { format!("{} {}", clock::span(d.abs() * 60), if d > 0 { "more" } else { "less" }) }
}
/// Only a real jump gets a color: 15 minutes and a fifth of what it was.
pub fn jumped(now: i64, was: i64) -> bool { now - was >= 900 && (now - was) * 5 >= was }

#[cfg(test)]
mod tests {
    use super::*;
    fn s(k: &str, a: Ts, b: Ts, visit: bool) -> Session { Session { key: k.into(), name: k.into(), kind: "".into(), video: false, start: a, end: b, day: 5, visit, private: false, site: false } }
    #[test]
    fn adds_up() {
        let v = [s("a", 0, 100, true), s("b", 100, 400, true), s("a", 400, 500, true), s("a", 510, 600, false)];
        let r = by_app(&v, None);
        assert_eq!((r[0].key.as_str(), r[0].secs), ("b", 300));
        assert_eq!((r[1].secs, r[1].visits, r[1].longest), (290, 2, 190));
        assert_eq!(total(&v, Some(450)), 450);
        assert_eq!(by_day(&v, 4, 3), [0, 590, 0]);
    }
    #[test]
    fn changes() {
        assert_eq!(change(3600, 1800), "30m more");
        assert_eq!(change(60, 119), "the same");
        assert!(jumped(4200, 2100) && !jumped(2220, 1860) && !jumped(36000, 34000));
    }
}
