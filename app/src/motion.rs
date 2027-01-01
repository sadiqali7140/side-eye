//! Moves her face and her eye from one pose to the next. Nothing here loops.
use crate::face::{Eye, Look, Pose};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

fn ease(t: f32) -> f32 { 1. - (1. - t.clamp(0., 1.)).powi(3) }

struct Step<T> { to: T, wait: u64, ms: u64 }
struct Run<T> { now: T, from: T, start: Instant, steps: VecDeque<Step<T>> }
impl<T: Copy> Run<T> {
    fn new(now: T) -> Self { Run { now, from: now, start: Instant::now(), steps: VecDeque::new() } }
    fn go(&mut self, at: Instant, still: bool, steps: Vec<Step<T>>) {
        if still { if let Some(s) = steps.last() { self.now = s.to } self.steps.clear(); return }
        self.from = self.now; self.start = at; self.steps = steps.into();
    }
    /// True while something is still to come.
    fn tick(&mut self, at: Instant, mix: impl Fn(T, T, f32) -> T) -> bool {
        while let Some(s) = self.steps.front() {
            let t = at.saturating_duration_since(self.start).as_millis() as i64 - s.wait as i64;
            if t < 0 { return true }
            if t < s.ms as i64 { self.now = mix(self.from, s.to, ease(t as f32 / s.ms as f32)); return true }
            self.now = s.to; self.from = s.to; self.start += Duration::from_millis(s.wait + s.ms); self.steps.pop_front();
        }
        false
    }
}

pub struct Mover { pub look: Look, run: Run<Pose>, pub still: bool, over: bool, next: Instant, dice: u64 }
impl Mover {
    pub fn new() -> Self { Mover { look: Look::Bored, run: Run::new(Look::Bored.pose()), still: false, over: false, next: Instant::now(), dice: 0x9e37 } }
    pub fn pose(&self) -> Pose { self.run.now }
    fn go(&mut self, steps: Vec<Step<Pose>>) { self.run.go(Instant::now(), self.still, steps) }

    /// She is somewhere new: start looking away, then turn to you.
    pub fn arrive(&mut self, look: Look) {
        self.look = look; self.over = false;
        self.run.now = if look.fixed() || self.still { look.pose() } else { Look::Bored.pose() };
        self.go(vec![Step { to: look.pose(), wait: 160, ms: 320 }]);
        self.plan();
    }
    pub fn set(&mut self, look: Look) {
        if look == self.look { return }
        let (was, to) = (self.look, look.pose());
        self.look = look;
        self.go(match (was, look) {
            (_, Look::Asleep) => vec![Step { to, wait: 0, ms: 400 }],
            // one eye first, then the other
            (Look::Asleep, _) => vec![Step { to: Pose { lid_l: 1., ..to }, wait: 0, ms: 160 }, Step { to, wait: 80, ms: 200 }],
            _ => vec![Step { to, wait: 0, ms: 240 }],
        });
    }
    pub fn react(&mut self, how: &str) {
        let r = self.look.pose();
        self.over = !matches!(how, "rest");
        if self.look.fixed() {
            // asleep, she only lifts a brow at being poked
            if how == "press" && self.look == Look::Asleep { self.go(vec![Step { to: Pose { br: 0.8, ..r }, wait: 0, ms: 60 }]) } else if how == "rest" || how == "click" { self.go(vec![Step { to: r, wait: 0, ms: 160 }]) }
            return;
        }
        let one = |to, ms| vec![Step { to, wait: 0, ms }];
        self.go(match how {
            "hover" => one(Pose { br: (r.br + 1.).min(1.2), gx: r.gx * 0.3, ..r }.lid(r.lid_l * 0.75), 130),
            "press" => one(Pose { bl: -0.8, br: -0.8, ..r }.lid(0.85), 60),
            "click" => vec![Step { to: Pose { gx: 0., ..Look::Smirk.pose() }, wait: 0, ms: 140 }, Step { to: r, wait: 700, ms: 260 }],
            // down at the tile she is hiding behind
            "tile" => one(Pose { gx: 0.35, gy: 0.9, br: (r.br + 0.7).min(1.2), ..r }.lid(0.42), 130),
            _ => match how.split_once(' ').and_then(|(x, y)| Some((x.parse::<f32>().ok()?, y.parse::<f32>().ok()?))) {
                Some((x, y)) => one(Pose { gx: x, gy: y, ..r }.lid(r.lid_l.min(0.42)), 180),
                None => one(r, 180),
            },
        });
    }
    fn plan(&mut self) {
        self.dice = self.dice.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.next = Instant::now() + Duration::from_millis(5000 + (self.dice >> 40) % 5000);
    }
    pub fn tick(&mut self, at: Instant) -> bool {
        let busy = self.run.tick(at, Pose::mix);
        if !busy && at >= self.next {
            self.plan();
            if !self.look.fixed() && !self.over && !self.still { let r = self.look.pose(); self.go(vec![Step { to: r.lid(1.), wait: 0, ms: 70 }, Step { to: r, wait: 40, ms: 130 }]); return true }
        }
        busy
    }
    /// When to look again if nothing else happens.
    pub fn due(&self) -> Instant { self.next }
}

pub struct EyeMover { run: Run<Eye>, pub to: Eye, pub still: bool }
impl EyeMover {
    pub fn new(e: Eye) -> Self { EyeMover { run: Run::new(e), to: e, still: false } }
    pub fn now(&self) -> Eye { self.run.now }
    pub fn set(&mut self, to: Eye) {
        if to == self.to { return }
        let blink = to == Eye::YOU && self.to == Eye::AWAY;
        self.to = to;
        let steps = if blink { vec![Step { to: Eye { lid: 0.96, ..Eye::AWAY }, wait: 0, ms: 90 }, Step { to, wait: 60, ms: 320 }] } else { vec![Step { to, wait: 0, ms: 240 }] };
        self.run.go(Instant::now(), self.still, steps);
    }
    pub fn tick(&mut self, at: Instant) -> bool { self.run.tick(at, Eye::mix) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moves_end_where_they_should() {
        let mut m = Mover::new(); let t = Instant::now();
        for (how, want) in [("press", 0.85), ("click", Look::Bored.pose().lid_l)] {
            m.react(how);
            assert!(m.tick(t + Duration::from_millis(5)));
            m.tick(t + Duration::from_millis(3000));
            assert!((m.pose().lid_l - want).abs() < 0.01, "{how}");
        }
        m.set(Look::Asleep); m.tick(t + Duration::from_secs(4));
        m.set(Look::Smirk); m.tick(Instant::now() + Duration::from_millis(170));
        assert!(m.pose().lid_l > 0.9 && m.pose().lid_r < 0.5, "one eye opens first");
        m.still = true; m.set(Look::Flat);
        assert_eq!(m.pose(), Look::Flat.pose());
    }
}
