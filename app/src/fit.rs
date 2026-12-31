//! Sets a punchline: the largest size that keeps to its line count, with lines of even length.
use std::sync::LazyLock;
use ttf_parser::Face;

static FACE: LazyLock<Face<'static>> = LazyLock::new(|| Face::parse(include_bytes!("../ui/fonts/Gabarito-ExtraBold.ttf"), 0).expect("bundled font"));

fn width(text: &str, size: f32) -> f32 {
    let em = FACE.units_per_em() as f32;
    text.chars().map(|c| FACE.glyph_index(c).and_then(|g| FACE.glyph_hor_advance(g)).unwrap_or(600) as f32 / em * size - 0.02 * size).sum()
}
fn wrap(text: &str, size: f32, max: f32) -> Option<Vec<String>> {
    let mut out: Vec<String> = vec![];
    for w in text.split_whitespace() {
        if width(w, size) > max { return None }
        match out.last_mut() {
            Some(l) if width(&format!("{l} {w}"), size) <= max => { l.push(' '); l.push_str(w) }
            _ => out.push(w.into()),
        }
    }
    Some(out)
}
/// How uneven the lines are. A short first line looks worst.
fn ragged(l: &[String], size: f32) -> f32 {
    let w: Vec<f32> = l.iter().map(|t| width(t, size)).collect();
    let long = w.iter().copied().fold(0., f32::max);
    long - w.iter().copied().fold(f32::MAX, f32::min) + (long - w[0]) * 0.5
}
/// `steps` are sizes with the most lines each may take, biggest first.
pub fn fit(text: &str, max: f32, steps: &[(f32, usize)]) -> (Vec<String>, f32) {
    for &(size, most) in steps {
        let Some(lines) = wrap(text, size, max).filter(|l| l.len() <= most) else { continue };
        // try narrower edges while the line count holds, and keep the most even one
        let mut best = lines;
        let mut w = max;
        while best.len() > 1 && w > max * 0.45 {
            w -= 4.;
            match wrap(text, size, w) { Some(l) if l.len() == best.len() => if ragged(&l, size) < ragged(&best, size) { best = l }, _ => break }
        }
        return (best, size);
    }
    // a word wider than the surface: break nothing, just go small
    let size = steps.last().map_or(21., |s| s.0);
    (wrap(text, size, f32::MAX).unwrap_or_default(), (size * max / width(text, size)).min(size))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_line_fits_every_surface() {
        use crate::cece::{Fact, LINES, fill, split};
        let f = Fact { t: "Google Calendar".into(), h: 38520, n: 142, d: 121, p: 120, time: 1_800_000_000, weekday: 5, ..Default::default() };
        for l in LINES.iter() { for (max, steps) in [(262., crate::app::CARD), (304., crate::app::PANEL), (304., crate::app::TIGHT), (232., crate::app::SET)] {
            let (lines, size) = fit(&split(&fill(&l.text, &f)).1, max, steps);
            assert!(size >= 21. && lines.iter().all(|t| width(t, size) <= max + 0.5), "{}", l.text);
            assert!(lines.len() as f32 * size < 190., "{} lines at {size}: {}", lines.len(), l.text);
        } }
    }
    #[test]
    fn no_stubs() {
        let (l, _) = fit("I love someone with one thing going on.", 304., &[(28., 1), (24., 2)]);
        assert_eq!(l.len(), 2);
        assert!(l[1].len() > 12, "{l:?}");
    }
}
