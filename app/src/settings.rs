//! The twelve settings: eleven kept in the data file, and Start with Windows kept by Windows.
use crate::store::Store;
use crate::tracker::Limits;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings { pub level: u8, pub every: usize, pub hush: bool, pub idle: usize, pub video: usize, pub start: usize, pub sites: bool, pub color: usize, pub welcomed: bool, pub updates: bool, pub sounds: bool }
impl Default for Settings { fn default() -> Self { Settings { level: 1, every: 2, hush: false, idle: 2, video: 2, start: 4, sites: true, color: 0, welcomed: false, updates: true, sounds: true } } }

const IDLE: [(i64, &str); 5] = [(60, "1 min"), (120, "2 min"), (300, "5 min"), (600, "10 min"), (900, "15 min")];
const VIDEO: [(i64, &str); 5] = [(900, "15 min"), (1800, "30 min"), (3600, "1 hour"), (7200, "2 hours"), (10800, "3 hours")];
/// How often she says something new. Zero is at every opening.
const EVERY: [(i64, &str); 5] = [(0, "Every time I open it"), (1800, "Every 30 minutes"), (3600, "Every hour"), (7200, "Every 2 hours"), (10800, "Every 3 hours")];
const START: [&str; 7] = ["12 AM", "1 AM", "2 AM", "3 AM", "4 AM", "5 AM", "6 AM"];

impl Settings {
    pub fn load(s: &Store) -> Self {
        let d = Settings::default();
        let n = |k: &str, d: usize, max: usize| s.get(k).and_then(|v| v.parse::<usize>().ok()).filter(|v| *v <= max).unwrap_or(d);
        let b = |k: &str, d: bool| n(k, d as usize, 1) == 1;
        Settings { level: n("level", 1, 2) as u8, every: n("every", d.every, 4), hush: b("hush", d.hush), idle: n("idle", d.idle, 4), video: n("video", d.video, 4), start: n("start", d.start, 6), sites: b("sites", d.sites), color: n("color", 0, 3), welcomed: b("welcomed", false), updates: b("updates", true), sounds: b("sounds", true) }
    }
    pub fn save(&self, s: &Store) {
        for (k, v) in [("level", self.level as usize), ("every", self.every), ("hush", self.hush as usize), ("idle", self.idle), ("video", self.video), ("start", self.start), ("sites", self.sites as usize), ("color", self.color), ("welcomed", self.welcomed as usize), ("updates", self.updates as usize), ("sounds", self.sounds as usize)] {
            if s.set(k, &v.to_string()).is_err() { return }
        }
    }
    pub fn limits(&self) -> Limits { Limits { idle: IDLE[self.idle].0, video: VIDEO[self.video].0, start_hour: self.start as u32 } }
    /// Seconds between jokes, or None when each opening brings one.
    pub fn timer(&self) -> Option<i64> { Some(EVERY[self.every].0).filter(|s| *s > 0) }
    pub fn labels(&self) -> [&'static str; 4] { [IDLE[self.idle].1, VIDEO[self.video].1, START[self.start], EVERY[self.every].1] }
    /// -1 at the lowest, 1 at the highest
    pub fn ends(&self) -> [i32; 4] { [(self.idle, 4), (self.video, 4), (self.start, 6), (self.every, 4)].map(|(v, max)| if v == 0 { -1 } else if v == max { 1 } else { 0 }) }
    pub fn step(&mut self, which: usize, by: i32) {
        let (v, max) = match which { 0 => (&mut self.idle, 4), 1 => (&mut self.video, 4), 2 => (&mut self.start, 6), _ => (&mut self.every, 4) };
        *v = v.saturating_add_signed(by as isize).min(max);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn come_back_as_they_were() {
        let s = Store::memory();
        assert_eq!(Settings::load(&s), Settings::default());
        let mut a = Settings { level: 2, hush: true, sites: false, color: 3, updates: false, sounds: false, ..Default::default() };
        a.step(0, -1); a.step(1, 1); a.step(2, 9); a.step(3, -2);
        a.save(&s);
        assert_eq!(Settings::load(&s), a);
        assert_eq!(a.ends(), [0, 0, 1, -1]);
        assert_eq!((Settings::default().timer(), a.timer(), a.labels()[3]), (Some(3600), None, "Every time I open it"));
        s.set("color", "77").unwrap();
        assert_eq!(Settings::load(&s).color, 0);
    }
}
