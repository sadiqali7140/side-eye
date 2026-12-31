//! What Cece says, and when. She only knows names, times and counts.
use crate::clock::{self, Day, Ts};
use crate::store::Store;
use crate::totals::{self, App};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

const A_DAY: usize = 10;
const APART: i64 = 45 * 60;
const FRESH: i64 = 21 * 86400;

#[derive(Clone, Debug, PartialEq)]
pub struct Line { pub trigger: String, pub level: u8, pub text: String }

pub static LINES: LazyLock<Vec<Line>> = LazyLock::new(|| {
    [include_str!("../../data/lines/behaved.txt"), include_str!("../../data/lines/flirty.txt"), include_str!("../../data/lines/feral.txt")].iter().enumerate()
        .flat_map(|(level, file)| file.lines().filter_map(move |l| l.split_once(" | ").map(|(t, x)| Line { trigger: t.trim().into(), level: level as u8, text: x.trim().into() }))).collect()
});

/// Something true right now. Higher is rarer.
#[derive(Clone, Debug, Default)]
pub struct Fact { pub trigger: String, pub rare: u8, pub t: String, pub h: i64, pub n: i64, pub d: i64, pub p: i64, pub time: Ts, pub weekday: Day }

pub fn fill(text: &str, f: &Fact) -> String {
    let mut s = text.replace("{t}", &f.t).replace("{n}", &f.n.to_string()).replace("{d}", &f.d.to_string()).replace("{p}", &f.p.to_string());
    if s.contains("{h}") { s = s.replace("{h}", &clock::spoken(f.h)) }
    if s.contains("{time}") { s = s.replace("{time}", &clock::clock(f.time)) }
    if s.contains("{weekday}") { s = s.replace("{weekday}", clock::DAYS[clock::weekday(f.weekday) as usize]) }
    // a line may open with a number of minutes or an app; either way it starts like a sentence
    let mut c = s.chars();
    match c.next() { Some(x) => x.to_uppercase().collect::<String>() + c.as_str(), None => s }
}

/// Setup and punchline. A `||` in the line decides; otherwise the first sentence is the setup.
pub fn split(text: &str) -> (String, String) {
    if let Some((a, b)) = text.split_once("||") { return (a.trim().into(), b.trim().into()) }
    let b = text.as_bytes();
    for i in 0..b.len().saturating_sub(2) {
        if matches!(b[i], b'.' | b'?') && b[i + 1] == b' ' { return (text[..=i].into(), text[i + 2..].trim().into()) }
        if matches!(b[i], b'.' | b'?') && b[i + 1] == b'"' && b.get(i + 2) == Some(&b' ') && b.get(i + 3).is_some_and(|c| c.is_ascii_uppercase()) { return (text[..i + 2].into(), text[i + 3..].trim().into()) }
    }
    (String::new(), text.into())
}

pub struct Now { pub at: Ts, pub start_hour: u32, pub sites: bool, pub front: Option<String> }

/// Everything true about today that she could remark on.
pub fn facts(store: &Store, now: &Now) -> Vec<Fact> {
    let today = clock::day_of(now.at, now.start_hour);
    let allowed = |s: &crate::store::Session| !s.private && (now.sites || !s.site);
    let load = |a: Day, b: Day| -> Vec<_> { store.sessions(a, b).unwrap_or_default() };
    let all = load(today, today);
    if all.is_empty() { return vec![] }
    let open: Vec<_> = all.iter().filter(|s| allowed(s)).cloned().collect();
    let apps = totals::by_app(&open, None);
    let total = totals::total(&all, None);
    let mut out: Vec<Fact> = vec![];
    let mut add = |trigger: &str, rare: u8, f: Fact| out.push(Fact { trigger: trigger.into(), rare, time: if f.time == 0 { now.at } else { f.time }, weekday: today, ..f });
    let of = |a: &App| Fact { t: a.name.clone(), h: a.secs, n: a.visits, ..Default::default() };

    for a in &apps {
        let busy = a.secs >= 1500 || a.visits >= 8;
        if busy { add(&format!("app:{}", a.key), 5, of(a)); if !a.kind.is_empty() { add(&format!("cat:{}", a.kind), 4, of(a)) } }
        // a bank or a job board is worth a remark after seconds
        else if a.secs >= 60 && matches!(a.kind.as_str(), "bank" | "dating" | "jobs" | "health" | "adult" | "food" | "settings") { add(&format!("cat:{}", a.kind), 6, of(a)) }
        if a.video && a.kind != "meetings" && a.secs >= 5400 { add("video", 4, of(a)) }
        if a.visits == 1 && a.secs < 60 && now.front.as_deref() != Some(&a.key) && now.at - a.first < 1800 { add("brief_open", 3, of(a)) }
    }
    if let Some(a) = apps.iter().max_by_key(|a| a.visits).filter(|a| a.visits >= 30) { add("many_visits", 4, of(a)) }
    if let Some(a) = apps.first() {
        if a.secs >= 10800 && a.secs * 2 >= total { add("one_app", 4, of(a)) }
        let run = 1 + (1..5).take_while(|d| { let day: Vec<_> = load(today - d, today - d); totals::by_app(&day, None).first().is_some_and(|b| b.key == a.key) }).count();
        if run == 5 && a.secs >= 3600 { add("streak", 8, of(a)) }
    }
    if let Some(a) = apps.iter().max_by_key(|a| a.longest).filter(|a| a.longest >= 5400) { add("long_stretch", 5, Fact { h: a.longest, ..of(a) }) }
    let current = now.front.as_ref().and_then(|k| apps.iter().find(|a| a.key == *k)).or(apps.first());
    // midnight up to the start of the day; a day that starts at midnight has no late night
    if clock::hour(now.at) < now.start_hour { if let Some(a) = current { add("late_night", 6, of(a)) } }
    if clock::weekday(today) >= 5 && total >= 7200 { if let Some(a) = apps.first() { add("weekend", 4, Fact { h: total, ..of(a) }) } }
    if total >= 36000 { add("long_day", 7, Fact { h: total, ..Default::default() }) }
    if total >= 3600 { add("any", 0, Fact { h: total, ..Default::default() }) }
    let first = all[0].start;
    if clock::hour(first) >= 12 && now.at - first < 5400 { add("late_start", 6, Fact { time: first, ..Default::default() }) }
    if let Some(w) = all.windows(2).last().filter(|w| w[1].start - w[0].end >= 7200 && now.at - w[1].start < 1200) { add("gap", 6, Fact { h: w[1].start - w[0].end, ..Default::default() }) }
    let before = load(today - 1, today - 1);
    if let (Some(end), was) = (before.iter().map(|s| s.end).max(), totals::total(&before, None)) {
        if now.at - first < 14400 {
            if was < 3600 { add("short_day", 5, Fact { h: was, ..Default::default() }) }
            else if clock::hour(end) < 17 && clock::hour(end) >= 8 && clock::weekday(today - 1) < 5 { add("early_finish", 6, Fact { time: end, ..Default::default() }) }
        }
    }
    let was = totals::total(&load(today - 7, today - 7), Some(clock::days_ago(now.at, 7)));
    if was >= 3600 && total >= 1800 {
        let p = (total - was) * 100 / was;
        if p >= 40 { add("up", 5, Fact { p, ..Default::default() }) } else if p <= -40 { add("down", 5, Fact { p: -p, ..Default::default() }) }
    }
    for a in apps.iter().take(8).filter(|a| a.secs >= 120) {
        if let Some(d) = store.last_used(&a.key, today).filter(|d| today - d >= 21) { add("return", 8, Fact { d: (today - d) as i64, ..of(a) }) }
    }
    out
}

/// A number in a line has to be worth saying.
fn fits(l: &str, f: &Fact) -> bool { !(l.contains("{n}") && f.n < 3) && !(l.contains("{h}") && f.h < 1) && fill(l, f).chars().count() <= 96 }

pub fn pick(store: &Store, now: &Now, level: u8, dice: &mut impl FnMut(usize) -> usize) -> Option<(Line, Fact)> {
    let today = clock::day_of(now.at, now.start_hour);
    let past = store.remarks_since(now.at - FRESH);
    let mine: Vec<_> = past.iter().filter(|r| r.day == today && !r.trigger.ends_with("_ready")).collect();
    if mine.len() >= A_DAY || past.last().is_some_and(|r| now.at - r.at < APART && now.at >= r.at) { return None }
    let told: HashSet<&str> = past.iter().map(|r| r.line.as_str()).collect();
    let used: HashSet<&str> = mine.iter().map(|r| r.trigger.as_str()).collect();
    let extra: Vec<Line> = store.extra_lines().into_iter().map(|(trigger, level, text)| Line { trigger, level, text }).collect();
    let mut by: HashMap<&str, Vec<&Line>> = HashMap::new();
    for l in LINES.iter().chain(&extra).filter(|l| l.level <= level && !told.contains(l.text.as_str())) { by.entry(&l.trigger).or_default().push(l) }
    let mut facts = facts(store, now);
    facts.retain(|f| !used.contains(f.trigger.as_str()) && by.get(f.trigger.as_str()).is_some_and(|v| v.iter().any(|l| fits(&l.text, f))));
    let top = facts.iter().map(|f| f.rare).max()?;
    facts.retain(|f| f.rare == top);
    let f = facts.swap_remove(dice(facts.len()));
    let lines: Vec<&&Line> = by[f.trigger.as_str()].iter().filter(|l| fits(&l.text, &f)).collect();
    // mostly the level that was chosen, sometimes a milder one
    let own: Vec<_> = lines.iter().filter(|l| l.level == level).collect();
    let mild: Vec<_> = lines.iter().filter(|l| l.level < level).collect();
    let from = if mild.is_empty() || (!own.is_empty() && dice(10) < 7) { own } else { mild };
    Some(((**from[dice(from.len())]).clone(), f))
}

/// "Your week's ready", once, on the first day of use after it ends.
pub fn ready(store: &Store, now: &Now, level: u8, dice: &mut impl FnMut(usize) -> usize) -> Option<Line> {
    use chrono::Datelike;
    let today = clock::day_of(now.at, now.start_hour);
    let monday = today - clock::weekday(today);
    let first = today - clock::date(today).day0() as i32;
    let told = store.remarks_since(now.at - FRESH);
    for (key, since, from) in [("month", first, first - clock::date(first - 1).day() as i32), ("week", monday, monday - 7)] {
        let name = format!("{key}_told");
        if store.get(&name).and_then(|v| v.parse::<Day>().ok()).is_some_and(|d| d >= since) { continue }
        let any = !store.sessions(from, since - 1).unwrap_or_default().is_empty();
        let _ = store.set(&name, &since.to_string());
        if !any { continue }
        let trigger = format!("{key}_ready");
        let v: Vec<_> = LINES.iter().filter(|l| l.trigger == trigger && l.level <= level && !told.iter().any(|r| r.line == l.text)).collect();
        if !v.is_empty() { return Some(v[dice(v.len())].clone()) }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::Ident;
    use crate::store::Row;
    fn noon() -> Ts { clock::from_local(chrono::NaiveDate::from_ymd_opt(2027, 1, 19).unwrap().and_hms_opt(15, 0, 0).unwrap()) }
    fn put(s: &Store, k: &str, kind: &str, start: Ts, secs: i64, visits: usize, private: bool, site: bool) {
        for i in 0..visits as i64 { s.save(&mut [Row { id: None, ident: Ident { key: k.to_lowercase(), name: k.into(), kind: kind.into(), private, site, ..Default::default() }, start: start + i * secs / visits as i64, end: start + (i + 1) * secs / visits as i64, day: clock::day_of(start, 4), visit: true }]).unwrap() }
    }
    fn when(at: Ts) -> Now { Now { at, start_hour: 4, sites: true, front: None } }
    fn has(f: &[Fact], t: &str) -> bool { f.iter().any(|f| f.trigger == t) }

    #[test]
    fn every_line_can_be_filled_and_split() {
        assert!(LINES.len() > 550);
        let f = Fact { t: "Google Calendar".into(), h: 38520, n: 142, d: 121, p: 120, time: noon(), weekday: 5, ..Default::default() };
        for l in LINES.iter() {
            let s = fill(&l.text, &f);
            assert!(!s.contains('{'), "{s}");
            let (a, b) = split(&s);
            assert!(!b.is_empty() && a.len() + b.len() <= s.len(), "{s}");
        }
        assert_eq!(split("12:14 AM. Go home. Now."), ("12:14 AM.".into(), "Go home. Now.".into()));
        assert_eq!(split("I saw that."), ("".into(), "I saw that.".into()));
        assert_eq!(split("One. Two. || Three."), ("One. Two.".into(), "Three.".into()));
    }
    #[test]
    fn notices_things() {
        let s = Store::memory(); let n = noon();
        put(&s, "Figma", "design", n - 14000, 12000, 1, false, false);
        put(&s, "Slack", "chat", n - 2000, 1800, 61, false, false);
        let f = facts(&s, &when(n));
        for t in ["app:figma", "cat:design", "cat:chat", "many_visits", "one_app", "long_stretch", "any"] { assert!(has(&f, t), "{t}") }
        assert!(!has(&f, "late_night") && !has(&f, "weekend"));
    }
    #[test]
    fn private_time_and_switched_off_sites_stay_out_of_it() {
        let s = Store::memory(); let n = noon();
        put(&s, "Secret", "adult", n - 9000, 4000, 1, true, false);
        put(&s, "YouTube", "social", n - 4000, 3000, 1, false, true);
        assert!(has(&facts(&s, &when(n)), "cat:social"));
        assert!(!has(&facts(&s, &when(n)), "cat:adult"));
        let off = facts(&s, &Now { sites: false, ..when(n) });
        assert!(off.iter().all(|f| f.t.is_empty()), "{off:?}");
    }
    #[test]
    fn paced_and_never_repeating() {
        let s = Store::memory(); let n = noon(); let mut seed = 7usize;
        let mut dice = |k: usize| { seed = seed.wrapping_mul(1103515245).wrapping_add(12345); (seed >> 8) % k };
        put(&s, "Figma", "design", n - 30000, 20000, 40, false, false);
        put(&s, "Slack", "chat", n - 9000, 5000, 61, false, false);
        let (mut at, mut lines, mut triggers) = (n, vec![], HashSet::new());
        for _ in 0..60 {
            if let Some((l, f)) = pick(&s, &when(at), 2, &mut dice) {
                assert!(triggers.insert(f.trigger.clone()), "trigger used twice");
                s.add_remark(&l.text, &l.trigger, "", at, clock::day_of(at, 4)).unwrap(); lines.push((at, l));
            }
            at += 600;
        }
        assert!(lines.len() >= 4 && lines.len() <= A_DAY, "{}", lines.len());
        assert!(lines.windows(2).all(|w| w[1].0 - w[0].0 >= APART));
        assert!(pick(&s, &when(at + 9000), 0, &mut dice).is_none_or(|(l, _)| l.level == 0));
    }
    #[test]
    fn announces_a_week_once() {
        let s = Store::memory(); let n = noon();
        put(&s, "Figma", "design", n - 7 * 86400, 5000, 1, false, false);
        let mut d = |_| 0;
        let got = [ready(&s, &when(n), 1, &mut d), ready(&s, &when(n + 60), 1, &mut d)];
        assert_eq!(got[0].as_ref().unwrap().trigger, "week_ready");
        assert!(got[1].is_none());
    }
}
