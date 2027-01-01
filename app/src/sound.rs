//! A soft tap for every press, made here rather than recorded.
use std::sync::LazyLock;
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

const RATE: u32 = 44_100;
static TAP: LazyLock<Vec<u8>> = LazyLock::new(|| wav(&knock(520., 1.25, 0.38, 0.013)));

/// Windows plays it on its own thread, and stops the one before.
pub fn tap() { let w: &'static [u8] = &TAP; unsafe { PlaySoundW(w.as_ptr() as _, std::ptr::null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT) }; }

/// A fingertip on wood: a note that starts `from` times higher, settles on `pitch`, and fades within a few hundredths of a second.
fn knock(pitch: f32, from: f32, loud: f32, fade: f32) -> Vec<i16> {
    let n = (RATE as f32 * fade * 7.) as usize;
    (0..n).map(|i| {
        let t = i as f32 / RATE as f32;
        // eased in over 1 ms and out at the end, so there is no crackle
        let ease = (t / 0.001).min(1.) * ((n - 1 - i) as f32 / (n as f32 * 0.2)).min(1.);
        let turn = std::f32::consts::TAU * pitch * (t + (from - 1.) * 0.006 * (1. - (-t / 0.006).exp()));
        let v = (turn.sin() + 0.25 * (turn * 2.7).sin() * (-t / (fade * 0.4)).exp()) * (-t / fade).exp() * ease;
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
    /// SIDE_EYE_SHOTS=folder also writes it, to listen to.
    #[test]
    fn is_short_and_clean() {
        let s: Vec<f32> = TAP[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32767.).collect();
        let peak = s.iter().fold(0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.15 && peak < 0.45, "peaks at {peak}");
        assert!(s.len() < RATE as usize / 8);
        assert!(s[0].abs() < 0.001 && s[s.len() - 1].abs() < 0.001, "starts and ends in silence");
        assert_eq!(u32::from_le_bytes(TAP[4..8].try_into().unwrap()) as usize, TAP.len() - 8);
        if let Some(d) = std::env::var_os("SIDE_EYE_SHOTS") { std::fs::write(std::path::Path::new(&d).join("tap.wav"), &*TAP).unwrap() }
    }
}
