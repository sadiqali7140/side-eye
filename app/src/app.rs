//! Turns saved time into what the card and the panel show. No Windows calls in here.
use crate::cece;
use crate::clock::{self, Day, Ts};
use crate::face::{self, Look};
use crate::fit::fit;
use crate::motion::Mover;
use crate::settings::Settings;
use crate::store::{Remark, Trouble};
use crate::totals::{self, App as Used};
use crate::tracker::Tracker;
use crate::update::Updater;
use crate::{AppRow, Bar, Card, Cell, Menu, Panel, Saying, Theme, Tile};
use chrono::Datelike;
use slint::{ComponentHandle, Image, ModelRc, SharedPixelBuffer, SharedString, VecModel};
use std::sync::{Arc, Mutex, MutexGuard};

type Steps = &'static [(f32, usize)];
pub const CARD: Steps = &[(40., 2), (34., 2), (30., 3), (26., 4), (22., 9)];
pub const PANEL: Steps = &[(36., 1), (30., 2), (26., 3), (22., 9)];
pub const TIGHT: Steps = &[(28., 1), (24., 2), (21., 9)];
pub const SET: Steps = &[(26., 1), (21., 9)];
const FIGURE: Steps = &[(52., 1), (44., 1), (36., 2)];
const NOTES: [&str; 3] = ["Dry, and safe for work.", "Teasing, never explicit.", "Dark and crude. No topic is safe."];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View { Today, Week, Month, Settings }

pub struct App {
    pub tracker: Arc<Mutex<Tracker>>,
    pub set: Settings,
    pub trouble: Option<Trouble>,
    pub tried: bool,
    pub view: View,
    /// 0 is this week or month, -1 the one before
    pub week: i32,
    pub month: i32,
    /// The question before erasing is up.
    pub asking: bool,
    /// The day the history was erased: until something is recorded, she greets a stranger.
    pub erased: Option<Day>,
    pub held_app: Option<String>,
    pub held_day: Option<usize>,
    pub held_row: Option<usize>,
    pub answer: i32,
    pub startup: bool,
    pub update: Arc<Updater>,
    pub still: bool,
    pub mover: Mover,
    /// For tests and pictures: a fixed clock and a fixed last input.
    pub clock: Option<Ts>,
}

fn say(text: &str, max: f32, steps: Steps) -> Saying {
    let text = curly(text);
    let (fact, turn) = cece::split(&text);
    let (lines, size) = fit(&turn, max, steps);
    Saying { fact: fact.into(), lines: strings(lines), size }
}
/// Straight quotes in the files, proper ones on screen.
fn curly(s: &str) -> String {
    let mut open = true;
    s.replace('\'', "\u{2019}").chars().map(|c| if c == '"' { open = !open; if open { '\u{201d}' } else { '\u{201c}' } } else { c }).collect()
}
fn figure(text: &str, max: f32) -> Saying { let (l, size) = fit(text, max, FIGURE); Saying { fact: "".into(), lines: strings(l), size } }
fn strings<S: Into<SharedString>>(v: Vec<S>) -> ModelRc<SharedString> { list(v.into_iter().map(Into::into).collect()) }
fn list<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> { ModelRc::new(VecModel::from(v)) }
/// Keeps the rows that are there, so a bar can grow from its old height to its new one.
fn update<T: Clone + 'static>(old: ModelRc<T>, new: Vec<T>) -> Option<ModelRc<T>> {
    use slint::Model;
    if old.row_count() != new.len() || new.is_empty() { return Some(list(new)) }
    new.into_iter().enumerate().for_each(|(i, v)| old.set_row_data(i, v));
    None
}
pub fn image(p: &tiny_skia::Pixmap) -> Image { Image::from_rgba8_premultiplied(SharedPixelBuffer::clone_from_slice(p.data(), p.width(), p.height())) }

fn visits(n: i64) -> String { if n == 1 { "1 visit".into() } else { format!("{n} visits") } }
fn hint(a: &Used) -> String { if a.visits == 1 { "1 visit, start to finish".into() } else { format!("{}, longest {}", visits(a.visits), clock::span(a.longest)) } }

struct Span { from: Day, days: Vec<Option<i64>>, label: String, running: bool, first: usize, back: bool }

impl App {
    pub fn now(&self) -> Ts { self.clock.unwrap_or_else(clock::now) }
    pub fn lock(&self) -> MutexGuard<'_, Tracker> { self.tracker.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn today(&self) -> Day { clock::day_of(self.now(), self.set.start as u32) }
    pub fn first_launch(&self) -> bool { !self.set.welcomed && self.trouble.is_none() }

    pub fn save_settings(&self) { let mut t = self.lock(); t.limits = self.set.limits(); if let Some(s) = &t.store { self.set.save(s) } }

    /// Her line for today, if there is one to show.
    pub fn remark(&self) -> Option<Remark> {
        if self.set.hush { return None }
        let t = self.lock();
        t.store.as_ref()?.remarks_since(self.now() - 2 * 86400).into_iter().rev().find(|r| r.day == self.today())
    }
    /// A new line for this opening. One she has not shown yet goes first.
    pub fn joke_for_opening(&self, dice: &mut impl FnMut(usize) -> usize) {
        if self.set.timer().is_some() || self.set.hush || self.trouble.is_some() || self.first_launch() || self.remark().is_some_and(|r| !r.seen) { return }
        let t = self.lock();
        let Some(s) = &t.store else { return };
        let now = cece::Now { at: self.now(), start_hour: self.set.start as u32, sites: self.set.sites, front: t.front_key() };
        if let Some((l, f)) = cece::pick(s, &now, self.set.level, true, dice) { if s.add_remark(&l.text, &l.trigger, &cece::fill(&l.text, &f), now.at, self.today()).is_ok() { s.see_remarks() } }
    }
    /// What the minute brings: a finished week or month, or the next joke when the timer is up. True if she spoke.
    pub fn speak(&self, dice: &mut impl FnMut(usize) -> usize) -> bool {
        if self.set.hush || self.trouble.is_some() || self.first_launch() { return false }
        let t = self.lock();
        let Some(s) = &t.store else { return false };
        let Some(front) = t.front_key() else { return false };
        let now = cece::Now { at: self.now(), start_hour: self.set.start as u32, sites: self.set.sites, front: Some(front) };
        if let Some(l) = cece::ready(s, &now, self.set.level, dice) { return s.add_remark(&l.text, &l.trigger, &l.text, now.at, self.today()).is_ok() }
        if !self.set.timer().is_some_and(|every| cece::due(s, now.at, every)) { return false }
        cece::pick(s, &now, self.set.level, false, dice).is_some_and(|(l, f)| s.add_remark(&l.text, &l.trigger, &cece::fill(&l.text, &f), now.at, self.today()).is_ok())
    }
    fn nothing(&self) -> &'static str { if self.erased == Some(self.today()) { "Hi. Have we met?" } else { "Nothing yet. Open something. I\u{2019}ll wait." } }
    fn daily(&self) -> Option<Remark> {
        if self.set.hush { return None }
        let t = self.lock();
        t.store.as_ref()?.remarks_since(self.now() - 2 * 86400).into_iter().rev().find(|r| r.day == self.today() && !r.trigger.ends_with("_ready"))
    }
    /// The week or month she announced today opens on that period.
    pub fn open_at(&mut self) {
        self.week = 0; self.month = 0; self.held_day = None; self.held_app = None; self.held_row = None; self.view = View::Today;
        match self.remark().filter(|r| !r.seen).map(|r| r.trigger).as_deref() { Some("week_ready") => { self.view = View::Week; self.week = -1 } Some("month_ready") => { self.view = View::Month; self.month = -1 } _ => {} }
    }

    pub fn look(&self) -> Look {
        if self.trouble.is_some() { Look::Alarmed } else if self.set.hush { Look::Asleep } else if self.asking { Look::Bored } else if self.first_launch() { Look::Pleased } else if self.view == View::Settings { self.level_look() } else if self.daily().or_else(|| self.remark()).is_none() { Look::Bored } else { self.level_look() }
    }
    fn level_look(&self) -> Look { [Look::Flat, Look::Smirk, Look::Pleased][self.set.level as usize] }
    pub fn face(&self, size: f32, scale: f32) -> Image { image(&face::draw((size * scale).round() as u32, self.set.color, self.mover.pose())) }
    pub fn face_size(&self, card: bool) -> f32 {
        if card { return 84. }
        match self.view { View::Settings if !self.first_launch() => if self.asking { 92. } else { 64. }, View::Week if self.trouble.is_none() => 38., View::Month if self.trouble.is_none() => 68., _ => 92. }
    }

    fn today_tiles(&self, total: i64, apps: &[Used], was: &[Used], compared: bool, most: usize, height: f32, joke: Option<&Remark>) -> (Tile, Vec<Tile>, f32) {
        let tile = |i: usize, a: &Used| {
            let before = was.iter().find(|b| b.key == a.key).map_or(0, |b| b.secs);
            Tile {
                name: a.name.clone().into(), time: clock::span(a.secs).into(), app: i as i32, rank: i as i32, hint: hint(a).into(), tall: 0.,
                change: if !compared { "".into() } else if before < 60 { "new".into() } else { totals::change(a.secs, before).into() }, jumped: compared && before >= 60 && totals::jumped(a.secs, before),
                visits: a.visits.to_string().into(), share: format!("{}%", a.secs * 100 / total.max(1)).into(),
                // she has just said it, or it is the same number as the total
                longest: if joke.is_some_and(|r| r.trigger == "long_stretch" && r.text.contains(&a.name)) || a.longest / 60 == a.secs / 60 { "".into() } else { clock::span(a.longest).into() },
            }
        };
        let mut big = apps.first().map(|a| tile(0, a)).unwrap_or_default();
        big.app = 0;
        let mut rest: Vec<(i64, Tile)> = apps.iter().enumerate().skip(1).take(most - 1).map(|(i, a)| (a.secs, tile(i, a))).collect();
        let left = total / 60 - apps.iter().take(most).map(|a| a.secs / 60).sum::<i64>();
        if left > 0 && most > 3 { rest.push((left * 60, Tile { name: "The rest".into(), time: clock::span(left * 60).into(), app: -1, ..Default::default() })) }
        let thin = 28.;
        let room = height - 4. * rest.len().saturating_sub(1) as f32;
        let sum: i64 = rest.iter().map(|r| r.0).sum::<i64>().max(1);
        // each tile gets the least it can be read at; what is left is shared by time, so more time is never a smaller tile
        let spare = (room - thin * rest.len() as f32).max(0.);
        let mut used = 0.;
        let n = rest.len();
        for (i, r) in rest.iter_mut().enumerate() {
            r.1.tall = if i + 1 == n { room - used } else { (thin + spare * r.0 as f32 / sum as f32).round() };
            used += r.1.tall;
        }
        let top = apps.first().map_or(0, |a| a.secs) as f32;
        let split = if rest.is_empty() { 1. } else { (top / (top + sum as f32)).clamp(0.44, 0.56) };
        (big, rest.into_iter().map(|r| r.1).collect(), split)
    }

    /// Today's total and apps, with last week's same day up to the same time.
    fn day_data(&self) -> (i64, Vec<Used>, i64, Vec<Used>, String) {
        let (now, today) = (self.now(), self.today());
        let t = self.lock();
        let get = |d| t.store.as_ref().and_then(|s| s.sessions(d, d).ok()).unwrap_or_default();
        let (a, b) = (get(today), get(today - 7));
        let cut = Some(clock::days_ago(now, 7));
        (totals::total(&a, None), totals::by_app(&a, None), totals::total(&b, cut), totals::by_app(&b, cut), clock::DAYS[clock::weekday(today) as usize].into())
    }
    fn compare(total: i64, was: i64, day: &str) -> (String, bool) {
        if was < 60 { return (String::new(), false) }
        (format!("{} {} last {day}", totals::change(total, was), if total / 60 == was / 60 { "as" } else { "than" }), totals::jumped(total, was))
    }

    pub fn theme(&self, t: &Theme<'_>) { t.set_index(self.set.color as i32); t.set_still(self.still) }

    pub fn fill_card(&self, c: &Card) {
        self.theme(&c.global::<Theme>());
        let (total, apps, was, before, day) = self.day_data();
        let said = self.remark();
        if self.trouble.is_some() {
            c.set_say(say("I can\u{2019}t read my notes. Nothing is being recorded.", 262., CARD)); c.set_plain("Click the eye to see what to do.".into());
            return;
        }
        if total < 60 && said.is_none() {
            let hush = self.set.hush;
            c.set_say(if hush { figure("Hush", 262.) } else { say(self.nothing(), 262., CARD) });
            c.set_plain(if hush { "No apps to show yet." } else { "An app shows up here after two seconds of use." }.into());
            return;
        }
        let (note, jumped) = Self::compare(total, was, &day[..3]);
        match &said {
            Some(r) => { c.set_say(say(&r.text, 262., CARD)); c.set_total(clock::span(total).into()); c.set_note(if note.is_empty() { "today".into() } else { note.into() }) }
            None => { c.set_say(figure(&clock::span(total), 262.)); c.set_under("Today so far".into()); c.set_note(note.into()) }
        }
        c.set_jumped(jumped);
        let (big, rest, split) = self.today_tiles(total, &apps, &before, false, 3, 116., None);
        c.set_big(big); c.set_rest(list(rest)); c.set_split(split * 268.);
    }
    pub fn fill_menu(&self, m: &Menu) { self.theme(&m.global::<Theme>()); m.set_hush(self.set.hush); }

    fn span(&self) -> Span {
        let today = self.today();
        let t = self.lock();
        let first = t.store.as_ref().and_then(|s| s.first_day()).unwrap_or(today);
        let (from, count, label, lead) = if self.view == View::Week {
            let monday = today - clock::weekday(today) + self.week * 7;
            (monday, 7, clock::week_label(monday), 0)
        } else {
            let d = clock::date(today);
            let m = d.year() * 12 + d.month0() as i32 + self.month;
            let at = |m: i32| chrono::NaiveDate::from_ymd_opt(m.div_euclid(12), m.rem_euclid(12) as u32 + 1, 1).unwrap_or(d).num_days_from_ce();
            (at(m), (at(m + 1) - at(m)) as usize, format!("{} {}", clock::MONTHS[m.rem_euclid(12) as usize], m.div_euclid(12)), clock::weekday(at(m)) as usize)
        };
        let sessions = t.store.as_ref().and_then(|s| s.sessions(from, from + count as i32 - 1).ok()).unwrap_or_default();
        let days = totals::by_day(&sessions, from, count).into_iter().enumerate().map(|(i, v)| if from + i as i32 > today { None } else { Some(v) }).collect();
        Span { from, days, label, running: from + count as i32 > today, first: lead, back: first < from }
    }

    pub fn fill_panel(&mut self, p: &Panel) {
        self.theme(&p.global::<Theme>());
        p.set_view(self.view as i32);
        if self.first_launch() {
            p.set_mode(1); p.set_answer(self.answer);
            p.set_say(say("I\u{2019}m Cece. I\u{2019}m copied on everything now.", 304., PANEL));
            return;
        }
        if self.view == View::Settings { return self.fill_settings(p) }
        if let Some(t) = self.trouble {
            p.set_mode(2); p.set_under("".into());
            p.set_say(say("I can\u{2019}t read my notes. Nothing is being recorded.", 304., PANEL));
            p.set_plain(match (t, self.tried) {
                (Trouble::Newer, _) => "The file with your times was made by a newer Side-eye. Update this one, then try again.",
                (Trouble::Locked, _) => "The file with your times belongs to another Windows account or PC. Sign in to that account to read it.",
                (Trouble::Full, _) => "The disk is full. Free some space, then try again.",
                (Trouble::Stopped, _) => "Recording stopped twice. Try again, or quit and open Side-eye once more.",
                (_, true) => "Still can\u{2019}t read them. Restart the PC, then try again.",
                _ => "The file with your times is locked or damaged. Close any backup or cleanup app, then try again.",
            }.into());
            return;
        }
        p.set_mode(0);
        if self.view == View::Today { self.fill_today(p) } else { self.fill_span(p) }
    }

    fn quiet(&self, p: &Panel, total: &str, under: &str) {
        p.set_say(figure(if self.set.hush { "Hush" } else { total }, 304.));
        p.set_under(if self.set.hush { "" } else { under }.into());
        p.set_total(if self.set.hush { total } else { "" }.into());
    }

    fn fill_today(&mut self, p: &Panel) {
        let (total, apps, was, before, day) = self.day_data();
        if total < 60 {
            p.set_mode(3); p.set_under("".into());
            p.set_say(if self.set.hush { figure("Hush", 304.) } else { say(self.nothing(), 304., PANEL) });
            p.set_plain("An app shows up here after two seconds of use.".into());
            return;
        }
        let said = self.daily();
        match &said { Some(r) => { p.set_say(say(&r.text, 304., PANEL)); p.set_under("".into()); p.set_total(clock::span(total).into()) } None => self.quiet(p, &clock::span(total), "Today so far") }
        let (note, jumped) = Self::compare(total, was, &day);
        p.set_note(if note.is_empty() { "Point at an app for more".into() } else { note.into() }); p.set_jumped(jumped);
        let (big, rest, split) = self.today_tiles(total, &apps, &before, was >= 60, 5, 222., said.as_ref());
        let held = self.held_app.as_ref().and_then(|k| apps.iter().take(5).position(|a| a.key == *k));
        p.set_chosen(held.map_or(-1, |i| i as i32)); p.set_held(held.map(|i| hint(&apps[i])).unwrap_or_default().into());
        p.set_big(big); p.set_rest(list(rest)); p.set_split((split * 308.).round());
    }

    fn fill_span(&mut self, p: &Panel) {
        let wk = self.view == View::Week;
        let s = self.span();
        let total: i64 = s.days.iter().flatten().sum();
        let used = s.days.iter().flatten().filter(|d| **d >= 60).count();
        let max = s.days.iter().flatten().copied().max().unwrap_or(0);
        let busy = s.days.iter().position(|d| *d == Some(max)).filter(|_| max >= 60);
        let mean = if used > 0 { total / used as i64 } else { 0 };
        let word = if wk { "week" } else { "month" };
        let at = if wk { self.week } else { self.month };
        p.set_label(s.label.clone().into()); p.set_back(s.back); p.set_next(at < 0);

        let trigger = format!("{word}_ready");
        let line = self.remark().filter(|r| r.trigger == trigger && at == -1);
        match line {
            Some(r) => { p.set_say(say(&r.text, 304., TIGHT)); p.set_under("".into()); p.set_total(clock::span(total).into()) }
            None if used == 0 && !self.set.hush => { p.set_say(say(&if s.running { self.nothing().to_string() } else { format!("Nothing all {word}. I hope it was a beach.") }, 304., TIGHT)); p.set_under("".into()); p.set_total("0m".into()) }
            None => self.quiet(p, &clock::span(total), &if s.running { format!("This {word} so far") } else { format!("All {word}") }),
        }
        p.set_note(if used == 0 { if s.running { "Days fill in as you use the PC.".into() } else { "The PC was off, or nobody touched it.".into() } } else if used == 1 { "1 day used".into() } else { format!("{} a day, {used} days used", clock::span(mean)).into() });

        let name = |i: usize| { let d = s.from + i as i32; let w = clock::DAYS[clock::weekday(d) as usize]; if wk { w.to_string() } else { format!("{} {}", &w[..3], clock::date(d).day()) } };
        let brief = |i: usize| -> String {
            let Some(v) = s.days[i] else { return format!("{}: not yet", name(i)) };
            if v < 60 { return format!("{}: nothing", name(i)) }
            let off = v - mean;
            let tail = if used < 2 { String::new() } else if Some(i) == busy { ", the busiest".into() } else if off.abs() < 300 { ", a usual day".into() } else { format!(", {} {} average", clock::span(off.abs()), if off > 0 { "over" } else { "under" }) };
            format!("{}: {}{}", name(i), clock::span(v), tail)
        };
        let top = max.max(3600) as f32;
        if wk {
            let bars = (0..7).map(|i| { let v = s.days[i]; let n = v.unwrap_or(0); Bar {
                day: clock::DAYS[i][..3].into(), time: match v { None => "".into(), Some(n) if n < 60 => "0".into(), Some(n) => clock::span(n).trim_end_matches(if n >= 3600 { "m" } else { "" }).into() },
                tall: n as f32 / top, load: if Some(i) == busy { 4 } else { 1 + (n as f32 / top * 2.999) as i32 }.min(4), weekend: i > 4, hint: brief(i).into(), empty: n < 60 } }).collect();
            if let Some(m) = update(p.get_bars(), bars) { p.set_bars(m) }
            p.set_mean(if used > 1 { mean as f32 / top } else { 0. });
        } else {
            let mut cells = vec![Cell { n: "".into(), heat: -2, hint: "".into() }; s.first];
            cells.extend((0..s.days.len()).map(|i| Cell { n: (i + 1).to_string().into(), heat: match s.days[i] { None => -1, Some(v) if v < 60 => 0, Some(v) => (1 + (v as f32 / top * 3.999) as i32).min(4) }, hint: brief(i).into() }));
            if let Some(m) = update(p.get_cells(), cells) { p.set_cells(m) }
        }
        p.set_perch(if wk { self.held_day.or(busy).map_or(-1, |i| i as i32) } else { -1 });
        p.set_chosen(self.held_day.map_or(-1, |i| (i + if wk { 0 } else { s.first }) as i32));

        let sessions = self.lock().store.as_ref().and_then(|d| d.sessions(s.from, s.from + s.days.len() as i32 - 1).ok()).unwrap_or_default();
        let apps = totals::by_app(&sessions, None);
        let rows: Vec<AppRow> = apps.iter().filter(|a| a.secs >= 60).take(3).map(|a| AppRow { name: a.name.clone().into(), time: clock::span(a.secs).into(), share: a.secs as f32 / total.max(1) as f32, hint: hint(a).into() }).collect();
        let mut facts = vec![];
        if let Some(a) = apps.iter().max_by_key(|a| a.visits).filter(|a| a.visits > 1) { facts.push(format!("Most visited: {}, {} times", a.name, a.visits)) }
        if let Some(a) = apps.iter().max_by_key(|a| a.longest).filter(|a| a.longest >= 60) { facts.push(format!("Longest stretch: {}, {}", a.name, clock::span(a.longest))) }
        let held = self.held_row.filter(|i| *i < rows.len());
        p.set_held(held.map(|i| rows[i].hint.clone()).or(self.held_day.map(|i| brief(i).into())).unwrap_or_default());
        p.set_chosen_app(held.map_or(-1, |i| i as i32));
        if let Some(m) = update(p.get_apps(), rows) { p.set_apps(m) }
        p.set_facts(strings(facts));
    }

    fn fill_settings(&self, p: &Panel) {
        if p.get_mode() == 1 || self.trouble.is_none() { p.set_mode(0) }
        let line = self.sample();
        if self.trouble.is_some() { p.set_say(say("I can\u{2019}t read my notes. Nothing is being recorded.", 232., SET)); p.set_under("".into()) }
        else if self.set.hush { p.set_say(say("Names and times stay. Hush.", 232., SET)); p.set_under("".into()) }
        else { p.set_say(say(&line, 232., SET)); p.set_under("".into()) }
        p.set_level(self.set.level as i32); p.set_level_note(NOTES[self.set.level as usize].into());
        p.set_hush(self.set.hush); p.set_sites(self.set.sites); p.set_startup(self.startup);
        p.set_updates(self.set.updates); p.set_updates_note(self.update.says(self.set.updates).into());
        if let Some(m) = update(p.get_limits(), self.set.labels().map(SharedString::from).to_vec()) { p.set_limits(m) }
        if let Some(m) = update(p.get_ends(), self.set.ends().to_vec()) { p.set_ends(m) }
        p.set_sites_note(if self.set.sites { "Page titles are read, then forgotten. Chrome hides which windows are Incognito, so they count." } else { "Browsers count as one app, video included. Page titles are not read at all." }.into());
        p.set_can_erase(self.trouble.is_none());
        p.set_version(concat!("Side-eye ", env!("CARGO_PKG_VERSION"), " by Sadiq Ali").into());
    }
    /// How each level sounds, right where it is chosen.
    fn sample(&self) -> String { ["Figma, 6 hours. The rectangle was fine the first time.", "You ignored me all day. Do it again tomorrow.", "Gone two hours. I\u{2019}d picked your casket."][self.set.level as usize].into() }

    /// Where her eyes go when the pointer is on day `i`.
    pub fn toward(&self, what: &str) -> String {
        if let Some(i) = what.strip_prefix("day:").and_then(|v| v.parse::<f32>().ok()) {
            let s = self.span();
            let max = s.days.iter().flatten().max().copied();
            let at = self.held_day.or(s.days.iter().position(|d| *d == max)).unwrap_or(0) as f32;
            return if i == at { "0 0.6".into() } else { format!("{} 0.2", (i - at).signum()) };
        }
        if let Some(i) = what.strip_prefix("cell:").and_then(|v| v.parse::<usize>().ok()) { return format!("{} 0.9", ((i % 7) as f32 - 1.) / 5. * 1.1 - 0.1) }
        what.into()
    }
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;
