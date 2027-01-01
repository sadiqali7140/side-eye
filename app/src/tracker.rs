//! Turns "this window is in front" into saved time. No Windows calls in here, so every rule can be tested.
use crate::apps::Ident;
use crate::clock::{self, Day, Ts};
use crate::store::{Row, Store, Trouble};

const PASSING: i64 = 2;
const SAVE_EVERY: i64 = 60;
const PATIENCE: i64 = 600;
/// A tick this late means the PC was asleep.
const ASLEEP: i64 = 45;

#[derive(Clone, Copy, Debug)]
pub struct Limits { pub idle: i64, pub video: i64, pub start_hour: u32 }

pub struct Tracker {
    pub limits: Limits,
    pub store: Option<Store>,
    /// What is in front. None for the taskbar, Side-eye itself, or a locked screen.
    front: Option<Ident>,
    since: Ts,
    open: Option<Row>,
    /// Finished rows that are not safely in the file yet.
    unsaved: Vec<Row>,
    /// The last app that counted; coming back to it from a detour is the same visit.
    last: Option<String>,
    away: bool,
    ticked: Ts,
    saved: Ts,
    failing: Option<(Ts, Trouble)>,
}

impl Tracker {
    pub fn new(store: Option<Store>, limits: Limits, now: Ts) -> Self {
        Tracker { limits, store, front: None, since: now, open: None, unsaved: vec![], last: None, away: false, ticked: now, saved: now, failing: None }
    }
    /// Trouble worth showing: only after ten minutes of failed saves.
    pub fn trouble(&self, now: Ts) -> Option<Trouble> { self.failing.filter(|f| now - f.0 >= PATIENCE).map(|f| f.1) }

    pub fn failing(&self) -> Option<Trouble> { self.failing.map(|f| f.1) }
    /// The app being used right now, if time is running.
    pub fn front_key(&self) -> Option<String> { self.open.as_ref().map(|r| r.ident.key.clone()) }

    fn limit(&self, i: &Ident) -> i64 { if i.video { self.limits.video } else { self.limits.idle } }
    /// How far this app's time may be shown: to the last input, or for video up to its limit.
    fn upto(&self, i: &Ident, now: Ts, input: Ts) -> Ts { if i.video { now.min(input + self.limits.video) } else { now.min(input) } }

    pub fn focus(&mut self, to: Option<Ident>, now: Ts, input: Ts) {
        if to == self.front { return self.tick(now, input) }
        self.tick(now, input);
        // a page title that changes inside the same site is not a new visit
        let same = matches!((&to, &self.front), (Some(a), Some(b)) if a.key == b.key && a.private == b.private && a.site == b.site);
        if !same { self.close(now.min(self.end_now(now, input))); self.since = now; }
        self.front = to;
    }
    fn end_now(&self, now: Ts, input: Ts) -> Ts { self.open.as_ref().map(|r| self.upto(&r.ident, now, input).max(r.end)).unwrap_or(now) }

    /// Called every few seconds, and before anything reads totals.
    pub fn tick(&mut self, now: Ts, input: Ts) {
        // a jump ends the time where it was last seen; so does a clock set back
        if now - self.ticked > ASLEEP || now < self.ticked {
            let at = self.ticked.min(now.max(self.ticked));
            self.close(at);
            self.since = now;
            self.last = None;
        }
        self.ticked = now;
        let Some(front) = self.front.clone() else { return self.save_due(now) };
        let idle = now - input;
        if idle >= self.limit(&front) {
            if !self.away { let end = self.end_now(now, input); self.close(end); self.away = true; self.last = None; }
            return self.save_due(now);
        }
        if self.away { self.away = false; self.since = input.max(self.ticked - 5).min(now); }
        if self.open.is_none() && now - self.since >= PASSING {
            let visit = self.last.as_deref() != Some(&front.key);
            self.last = Some(front.key.clone());
            self.open = Some(Row { id: None, day: self.day(self.since), start: self.since, end: self.since, ident: front.clone(), visit });
            self.saved = 0;
        }
        if self.open.is_some() {
            let mut end = self.end_now(now, input);
            // the new day starts: split the running time
            while let Some(r) = &self.open {
                let next = clock::day_start(r.day + 1, self.limits.start_hour);
                if end < next || next <= r.start { break }
                let ident = r.ident.clone();
                self.close(next);
                self.open = Some(Row { id: None, day: self.day(next), start: next, end: next, ident, visit: false });
                end = end.max(next);
            }
            if let Some(r) = &mut self.open { r.end = r.end.max(end) }
        }
        self.save_due(now);
    }
    fn day(&self, t: Ts) -> Day { clock::day_of(t, self.limits.start_hour) }

    fn close(&mut self, at: Ts) {
        if let Some(mut r) = self.open.take() { r.end = r.end.max(at.max(r.start)); self.unsaved.push(r); self.saved = 0; }
    }
    /// Lock, sleep, sign out, quit.
    pub fn stop(&mut self, now: Ts, input: Ts) {
        self.tick(now, input);
        let end = self.end_now(now, input);
        self.close(end);
        self.front = None;
        self.last = None;
        self.away = false;
        self.save(now);
    }
    fn save_due(&mut self, now: Ts) { if now - self.saved >= SAVE_EVERY || now < self.saved { self.save(now) } }

    pub fn save(&mut self, now: Ts) {
        self.saved = now;
        let Some(store) = &self.store else { self.unsaved.clear(); return };
        let done = self.unsaved.len();
        let mut rows = std::mem::take(&mut self.unsaved);
        rows.extend(self.open.clone());
        let result = if rows.is_empty() { Ok(()) } else { store.save(&mut rows) };
        if rows.len() > done { self.open = rows.pop() }
        match result {
            Ok(()) => self.failing = None,
            Err(t) => { self.unsaved = rows; self.failing = Some((self.failing.map_or(now, |f| f.0), t)); }
        }
    }
    /// After an erase nothing old may come back from memory.
    pub fn forget(&mut self, now: Ts) { self.open = None; self.unsaved.clear(); self.last = None; self.since = now; }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    fn app(k: &str) -> Option<Ident> { Some(Ident { key: k.into(), name: k.into(), video: k == "tube", ..Default::default() }) }
    fn noon() -> Ts { clock::from_local(NaiveDate::from_ymd_opt(2027, 1, 18).unwrap().and_hms_opt(12, 0, 0).unwrap()) }
    fn new() -> (Tracker, Ts) { let t = noon(); (Tracker::new(Some(Store::memory()), Limits { idle: 300, video: 3600, start_hour: 4 }, t), t) }
    /// input all the time, ticking every five seconds
    fn busy(t: &mut Tracker, from: Ts, to: Ts) { let mut n = from; while n <= to { t.tick(n, n); n += 5 } t.tick(to, to) }
    fn rows(t: &mut Tracker, now: Ts) -> Vec<(String, i64, bool)> { t.save(now); t.store.as_ref().unwrap().sessions(0, 9_999_999).unwrap().into_iter().map(|s| (s.key, s.end - s.start, s.visit)).collect() }
    fn r(k: &str, n: i64, v: bool) -> (String, i64, bool) { (k.into(), n, v) }

    #[test]
    fn switching_counts_a_visit() {
        let (mut t, n) = new();
        t.focus(app("a"), n, n); busy(&mut t, n, n + 100);
        t.focus(app("b"), n + 100, n + 100); busy(&mut t, n + 100, n + 160);
        assert_eq!(rows(&mut t, n + 160), [r("a", 100, true), r("b", 60, true)]);
    }
    #[test]
    fn passing_through_is_ignored() {
        let (mut t, n) = new();
        t.focus(app("a"), n, n); busy(&mut t, n, n + 60);
        t.focus(app("b"), n + 60, n + 60); t.focus(app("a"), n + 61, n + 61); busy(&mut t, n + 61, n + 91);
        assert_eq!(rows(&mut t, n + 91), [r("a", 60, true), r("a", 30, false)]);
    }
    #[test]
    fn the_taskbar_is_a_detour() {
        let (mut t, n) = new();
        t.focus(app("a"), n, n); busy(&mut t, n, n + 60);
        t.focus(None, n + 60, n + 60); busy(&mut t, n + 60, n + 80);
        t.focus(app("a"), n + 80, n + 80); busy(&mut t, n + 80, n + 100);
        assert_eq!(rows(&mut t, n + 100), [r("a", 60, true), r("a", 20, false)]);
    }
    #[test]
    fn idle_time_never_shows_and_totals_never_drop() {
        let (mut t, n) = new();
        t.focus(app("a"), n, n); busy(&mut t, n, n + 60);
        for s in (65..400).step_by(5) { t.tick(n + s, n + 60); assert_eq!(rows(&mut t, n + s), [r("a", 60, true)]); }
        busy(&mut t, n + 400, n + 430);
        assert_eq!(rows(&mut t, n + 430), [r("a", 60, true), r("a", 30, true)]);
    }
    #[test]
    fn a_short_pause_counts() {
        let (mut t, n) = new();
        t.focus(app("a"), n, n); busy(&mut t, n, n + 60);
        for s in (65..260).step_by(5) { t.tick(n + s, n + 60) }
        t.tick(n + 260, n + 260);
        assert_eq!(rows(&mut t, n + 260), [r("a", 260, true)]);
    }
    #[test]
    fn video_counts_to_its_limit() {
        let (mut t, n) = new();
        t.focus(app("tube"), n, n);
        for s in (0..5000).step_by(5) { t.tick(n + s, n) }
        assert_eq!(rows(&mut t, n + 5000), [r("tube", 3600, true)]);
    }
    #[test]
    fn a_new_day_splits_the_time() {
        let (mut t, _) = new();
        let four = clock::day_start(clock::day_of(noon(), 4) + 1, 4);
        t.focus(None, four - 60, four - 60); t.focus(app("a"), four - 60, four - 60); busy(&mut t, four - 60, four + 30);
        t.save(four + 30);
        let s = t.store.as_ref().unwrap().sessions(0, 9_999_999).unwrap();
        assert_eq!(s.iter().map(|s| (s.end - s.start, s.visit)).collect::<Vec<_>>(), [(60, true), (30, false)]);
        assert_eq!(s[0].day + 1, s[1].day);
    }
    #[test]
    fn sleep_ends_time_at_once() {
        let (mut t, n) = new();
        t.focus(app("a"), n, n); busy(&mut t, n, n + 60);
        t.tick(n + 9000, n + 9000); busy(&mut t, n + 9000, n + 9020);
        assert_eq!(rows(&mut t, n + 9020), [r("a", 60, true), r("a", 20, true)]);
    }
    #[test]
    fn a_clock_set_back_is_harmless() {
        let (mut t, n) = new();
        t.focus(app("a"), n, n); busy(&mut t, n, n + 60);
        busy(&mut t, n - 3600, n - 3580);
        assert_eq!(rows(&mut t, n - 3580), [r("a", 20, true), r("a", 60, true)]);
    }
    #[test]
    fn nothing_from_before_an_erase_returns() {
        let (mut t, n) = new();
        t.focus(app("a"), n, n); busy(&mut t, n, n + 60);
        t.forget(n + 60); t.store.as_ref().unwrap().erase().unwrap(); busy(&mut t, n + 60, n + 70);
        assert_eq!(rows(&mut t, n + 70), [r("a", 10, true)]);
    }
}
