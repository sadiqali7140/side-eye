//! Two soft taps, made here rather than recorded: one for a press, and a fainter one for pointing at something.
use std::cell::Cell;
use std::sync::LazyLock;
use std::time::{Duration, Instant};
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

const RATE: u32 = 44_100;
static TAP: LazyLock<Vec<u8>> = LazyLock::new(|| wav(&knock(210., 0.085, 0.011)));
static BRUSH: LazyLock<Vec<u8>> = LazyLock::new(|| wav(&knock(330., 0.022, 0.006)));
/// Sweeping across a row of tiles should patter, not rattle.
const APART: Duration = Duration::from_millis(70);
thread_local!(static LAST: Cell<Option<Instant>> = const { Cell::new(None) });

pub fn play(press: bool) {
    let now = Instant::now();
    if !press && LAST.get().is_some_and(|t| now.duration_since(t) < APART) { return }
    LAST.set(Some(now));
    let w: &'static [u8] = if press { &TAP } else { &BRUSH };
    // Windows plays it on its own thread, and stops the one before
    unsafe { PlaySoundW(w.as_ptr() as _, std::ptr::null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT) };
}

/// A fingertip on wood: a low note that fades within a few hundredths of a second, with a little of the note above it.
fn knock(pitch: f32, loud: f32, fade: f32) -> Vec<i16> {
    let n = (RATE as f32 * fade * 7.) as usize;
    (0..n).map(|i| {
        let t = i as f32 / RATE as f32;
        // eased in over 1.5 ms and out at the end, so there is no click
        let ease = (t / 0.0015).min(1.) * ((n - 1 - i) as f32 / (n as f32 * 0.2)).min(1.);
        let turn = std::f32::consts::TAU * pitch * (t + 0.004 * (1. - (-t / 0.004).exp()));
        let v = (turn.sin() + 0.3 * (turn * 2.7).sin() * (-t / (fade * 0.4)).exp()) * (-t / fade).exp() * ease;
        (v * loud * 32767.) as i16
    }).collect()
}
fn wav(s: &[i16]) -> Vec<u8> {
    let size = (s.len() * 2) as u32;
    let mut w = Vec::with_capacity(44 + size as usize);
    w.extend(b"RIFF"); w.extend((36 + size).to_le_bytes()); w.extend(b"WAVEfmt "); w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes()); w.extend(1u16.to_le_bytes()); w.extend(RATE.to_le_bytes()); w.extend((RATE * 2).to_le_bytes()); w.extend(2u16.to_le_bytes()); w.extend(16u16.to_le_bytes());
    w.extend(b"data"); w.extend(size.to_le_bytes());
    for v in s { w.extend(v.to_le_bytes()) }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    /// SIDE_EYE_SHOTS=folder also writes them, to listen to.
    #[test]
    fn are_short_soft_and_without_a_click() {
        let mut peaks = vec![];
        for (name, w, most) in [("tap", &*TAP, 0.1), ("brush", &*BRUSH, 0.03)] {
            let s: Vec<f32> = w[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32767.).collect();
            let peak = s.iter().fold(0f32, |m, v| m.max(v.abs()));
            assert!(peak > 0.005 && peak < most, "{name} peaks at {peak}");
            assert!(s.len() < RATE as usize / 10, "{name} is too long");
            assert!(s[0].abs() < 0.001 && s[s.len() - 1].abs() < 0.001, "{name} starts and ends in silence");
            assert!(s.windows(2).all(|p| (p[1] - p[0]).abs() < most * 0.2), "{name} jumps");
            assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize, w.len() - 8);
            peaks.push(peak);
            if let Some(d) = std::env::var_os("SIDE_EYE_SHOTS") { std::fs::write(std::path::Path::new(&d).join(format!("{name}.wav")), w).unwrap() }
        }
        assert!(peaks[1] < peaks[0] / 2., "pointing is fainter than pressing");
    }
}
