//! Draws Cece, and her eye for the taskbar. The shapes are the prototype's, in the same 100 by 100 box.
use std::sync::LazyLock;
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform};

/// Where her features are. Every expression and every frame between two of them is one of these.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose { pub gx: f32, pub gy: f32, pub lid_l: f32, pub lid_r: f32, pub bl: f32, pub br: f32, pub curve: f32, pub skew: f32, pub gape: f32 }

impl Pose {
    const REST: Pose = Pose { gx: 0., gy: 0., lid_l: 0., lid_r: 0., bl: 0., br: 0., curve: 0., skew: 0., gape: 0. };
    pub fn mix(self, to: Pose, k: f32) -> Pose {
        let m = |a: f32, b: f32| a + (b - a) * k;
        Pose { gx: m(self.gx, to.gx), gy: m(self.gy, to.gy), lid_l: m(self.lid_l, to.lid_l), lid_r: m(self.lid_r, to.lid_r), bl: m(self.bl, to.bl), br: m(self.br, to.br), curve: m(self.curve, to.curve), skew: m(self.skew, to.skew), gape: m(self.gape, to.gape) }
    }
    pub fn lid(self, v: f32) -> Pose { Pose { lid_l: v, lid_r: v, ..self } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Look { #[default] Bored, Smirk, Flat, Pleased, Asleep, Alarmed }
impl Look {
    pub fn pose(self) -> Pose {
        let r = Pose::REST;
        match self {
            Look::Bored => Pose { gx: 0.9, gy: 0.1, curve: -0.1, ..r }.lid(0.5),
            Look::Smirk => Pose { gx: 0.55, br: 0.9, curve: 0.35, skew: 1., ..r }.lid(0.44),
            Look::Flat => Pose { bl: -0.5, br: -0.5, curve: -0.6, ..r }.lid(0.6),
            Look::Pleased => Pose { bl: 0.3, br: 0.3, curve: 1., ..r }.lid(0.34),
            Look::Asleep => Pose { gy: 0.4, curve: 0.15, ..r }.lid(1.),
            Look::Alarmed => Pose { bl: 1., br: 1., gape: 1., ..r },
        }
    }
    pub fn fixed(self) -> bool { matches!(self, Look::Asleep | Look::Alarmed) }
}

/// backdrop, skin, hair, line, eye white, dot, lid, lip, ring; for each color theme
const INK: [[u32; 9]; 4] = [
    [0xab6e65, 0xddd3c3, 0x100906, 0x100906, 0xede7de, 0x100906, 0xca8379, 0xa03f40, 0xe59c8f],
    [0xffb37c, 0xf9f5ec, 0x032617, 0x032617, 0xfefdfa, 0x032617, 0xf68953, 0xca4b20, 0xf68953],
    [0xf2d26d, 0xfaf4eb, 0x33160d, 0x33160d, 0xfefdfa, 0x33160d, 0x38abb1, 0xbd3b26, 0x38abb1],
    [0xfea6a2, 0xfcf3ed, 0x091b3d, 0x091b3d, 0xfbfdff, 0x091b3d, 0x73abda, 0xc83846, 0x73abda],
];
const ALERT: u32 = 0xf4603a;

fn path(d: &str) -> Path {
    let mut b = PathBuilder::new();
    let spaced: String = d.chars().flat_map(|c| if c.is_ascii_alphabetic() { vec![' ', c, ' '] } else { vec![c] }).collect();
    let mut it = spaced.split_whitespace().peekable();
    let (mut cmd, mut x, mut y);
    (cmd, y) = ('M', 0f32);
    while let Some(t) = it.peek() {
        if let Some(c) = t.chars().next().filter(|c| c.is_ascii_alphabetic()) { cmd = c; it.next(); if c == 'Z' { b.close(); continue } }
        let mut n = || it.next().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.);
        match cmd {
            'M' => { (x, y) = (n(), n()); b.move_to(x, y); cmd = 'L' }
            'L' => { (x, y) = (n(), n()); b.line_to(x, y) }
            'H' => { x = n(); b.line_to(x, y) }
            'Q' => { let (a, c) = (n(), n()); (x, y) = (n(), n()); b.quad_to(a, c, x, y) }
            'C' => { let (a, c, e, f) = (n(), n(), n(), n()); (x, y) = (n(), n()); b.cubic_to(a, c, e, f, x, y) }
            _ => { n(); }
        }
    }
    b.finish().unwrap_or_else(|| PathBuilder::from_rect(Rect::from_xywh(0., 0., 0.01, 0.01).unwrap()))
}
fn oval(cx: f32, cy: f32, rx: f32, ry: f32) -> Path { PathBuilder::from_oval(Rect::from_xywh(cx - rx, cy - ry, rx * 2., ry * 2.).unwrap()).unwrap() }

/// Shapes that never change, parsed once.
struct Fixed { bun: Path, neck: Path, shoulders: Path, skin: Path, head: Path, nose: Path, hair: Path, knot: Path, strands: Path, loose: Path, choker: Path }
static FIXED: LazyLock<Fixed> = LazyLock::new(|| Fixed {
    bun: path("M43 15 C38 3 56 -3 66 4 C76 10 69 22 57 21 C49 22 45 20 43 15 Z"),
    neck: path("M44 82 L43 100 H65 L63 80 Z"), shoulders: path("M42 84 C42 92 38 96 29 99 M63 82 C64 91 70 95 80 98"),
    skin: path("M33 40 C33 68 40 88 52 88 C65 88 72 68 71 40 C60 28 44 28 33 40 Z"), head: path("M31.5 44 C31 68 39 86 51.5 88 C64 87 72 69 72 45"),
    nose: path("M52 58 C50 63 48 66 52 67"),
    hair: path("M29 53 C20 27 40 14 55 19 C73 15 84 34 74.5 55 C75 45 71 38 64 34.5 C59 32 57 28 56 24 C52 33 42 39 33 42.5 C31 46 30 49 29 53 Z"),
    knot: path("M50 14 C50 6 62 4 64 10 C65 16 56 17 56 12"), strands: path("M52 25 C47 31 40 35 34 37 M61 25 C66 28 71 33 73 39"),
    loose: path("M30 50 C28 58 24 62 27 71 M74 52 C78 58 74 64 79 70"), choker: path("M42.6 91.5 Q53 97 64.4 90.5"),
});

struct Pen { px: Pixmap, t: Transform }
impl Pen {
    fn paint(c: u32) -> Paint<'static> { let mut p = Paint::default(); p.set_color(Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, 255)); p.anti_alias = true; p }
    fn fill(&mut self, p: &Path, c: u32, clip: Option<&Mask>) { self.px.fill_path(p, &Self::paint(c), FillRule::Winding, self.t, clip) }
    fn line(&mut self, p: &Path, c: u32, w: f32, clip: Option<&Mask>) {
        self.px.stroke_path(p, &Self::paint(c), &Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, self.t, clip)
    }
    fn mask(&self, p: &Path) -> Mask { let mut m = Mask::new(self.px.width(), self.px.height()).unwrap(); m.fill_path(p, FillRule::Winding, true, self.t); m }
}

/// Her face in a round frame, `size` real pixels wide. Premultiplied RGBA.
pub fn draw(size: u32, theme: usize, p: Pose) -> Pixmap {
    let f = &*FIXED;
    let [bg, skin, hair, line, white, dot, lid, lip, ring] = INK[theme.min(3)];
    let k = size as f32 / 100.;
    let mut d = Pen { px: Pixmap::new(size.max(1), size.max(1)).unwrap(), t: Transform::from_scale(k, k) };
    d.fill(&oval(50., 50., 50., 50.), bg, None);
    d.fill(&f.bun, hair, None);
    d.fill(&f.neck, skin, None); d.line(&f.shoulders, line, 3., None);
    d.fill(&f.skin, skin, None); d.line(&f.head, line, 3.2, None);
    for (i, x) in [40f32, 62.].into_iter().enumerate() {
        let (l, s) = if i == 0 { (p.lid_l, -1.) } else { (p.lid_r, 1.) };
        let y = 47. + 12. * l;
        if l > 0.95 { d.line(&path(&format!("M{} 55.5 Q{} 61.5 {} 55.5 L{} 52.5", x - 5.5 * s, x + s, x + 7.5 * s, x + 11. * s)), line, 3.4, None); continue }
        let clip = d.mask(&oval(x, 54., 8., 7.));
        let block = |top: f32, h: f32| PathBuilder::from_rect(Rect::from_xywh(x - 10., top, 20., h.max(0.01)).unwrap());
        d.fill(&block(40., 28.), white, Some(&clip));
        d.fill(&oval(x + p.gx * 4., 55. + p.gy * 2., 3.9, 3.9), dot, Some(&clip));
        d.fill(&block(34., y - 34.), lid, Some(&clip));
        // the wing points outward on both eyes
        d.line(&path(&format!("M{} {} Q{} {} {} {} L{} {}", x - 6.6 * s, y + 0.6, x, y - 2.2, x + 7.5 * s, y + 0.4, x + 11. * s, y - 2.8)), line, 3.4, None);
    }
    d.line(&f.nose, line, 2.2, None);
    let (c, m) = (p.curve * 3.4, 76. + p.curve * 3.4 * 0.6);
    let (l, r) = (76. - c * 0.8, 76. - c * 0.8 - p.skew * 4.4);
    if p.gape <= 0.4 {
        d.fill(&path(&format!("M44 {l} Q48 {} 51 {} Q54 {} 58.5 {r} Q52 {} 44 {l} Z", m - 3., m - 1.6, m - 3., m + 5.4)), lip, None);
        d.line(&path(&format!("M43.5 {l} Q51 {} 59 {}", m + 1.4, r - 0.4)), line, 2.2, None);
    } else { d.fill(&oval(51., 77., 4. * p.gape, 5.4 * p.gape), dot, None) }
    d.fill(&f.hair, hair, None); d.line(&f.knot, bg, 2.2, None); d.line(&f.strands, bg, 1.8, None); d.line(&f.loose, line, 2.4, None);
    for (x, v, s) in [(39.5f32, p.bl, -1f32), (62.5, p.br, 1.)] {
        let (u, inner) = (v * 4.6, if v < 0. { 2. } else { 0. });
        d.line(&path(&format!("M{} {} Q{x} {} {} {}", x - 5.8 * s, 41.6 - u * 0.6 + inner, 38. - u, x + 7. * s, 41.8 - u * 0.8)), line, 3., None);
    }
    d.line(&f.choker, line, 4.4, None); d.fill(&oval(53.5, 96., 2.6, 2.6), ring, None);
    for x in [30.5, 73.] { d.line(&oval(x, 70., 3.4, 3.4), ring, 2.2, None) }
    // trim to the round frame, softly
    let round = d.mask(&oval(50., 50., 50., 50.));
    d.px.apply_mask(&round);
    d.px
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye { pub gx: f32, pub gy: f32, pub lid: f32, pub alert: bool }
impl Eye {
    pub const AWAY: Eye = Eye { gx: 1., gy: 0.3, lid: 0.45, alert: false };
    pub const YOU: Eye = Eye { gx: 0., gy: 0.1, lid: 0.2, alert: false };
    pub const HUSH: Eye = Eye { gx: 0., gy: 0.4, lid: 1., alert: false };
    pub const BROKEN: Eye = Eye { gx: 0., gy: 0., lid: 0., alert: true };
    pub fn mix(self, to: Eye, k: f32) -> Eye { let m = |a: f32, b: f32| a + (b - a) * k; Eye { gx: m(self.gx, to.gx), gy: m(self.gy, to.gy), lid: m(self.lid, to.lid), alert: to.alert } }
}
/// Her own eye, for the taskbar.
pub fn eye(size: u32, theme: usize, light_bar: bool, p: Eye) -> Pixmap {
    let [_, _, _, _, white, dot, lid, ..] = INK[theme.min(3)];
    let k = size as f32 / 32.;
    let mut d = Pen { px: Pixmap::new(size, size).unwrap(), t: Transform::from_scale(k, k) };
    let w = if size <= 16 { 3.4 } else if size <= 24 { 3. } else { 2.4 };
    let shape = oval(15.5, 17., 12.5, 11.);
    let clip = d.mask(&shape);
    let block = |h: f32| PathBuilder::from_rect(Rect::from_xywh(0., 0., 32., h.max(0.01)).unwrap());
    let shut = p.lid > 0.97;
    let y = if shut { 20. } else { 7. + 15. * p.lid };
    d.fill(&block(32.), white, Some(&clip));
    let r = if size <= 24 { 4.8 } else { 4.4 };
    d.fill(&oval(16. + p.gx * 6.6, 17. + p.gy * 4., r, r), dot, Some(&clip));
    if !p.alert { d.fill(&block(if shut { 32. } else { y }), lid, Some(&clip)) }
    d.line(&shape, if light_bar { dot } else { white }, w * 0.8, None);
    d.line(&path(&format!("M3 {} Q15 {} 27 {y} L31.5 {}", y + 1.5, y - 3., y - 5.)), dot, w, None);
    if p.alert {
        // a gap around the dot, so it reads on any taskbar color
        let mut clear = Paint { blend_mode: tiny_skia::BlendMode::Clear, ..Default::default() }; clear.anti_alias = true;
        d.px.fill_path(&oval(25., 7., 7., 7.), &clear, FillRule::Winding, d.t, None);
        d.fill(&oval(25., 7., 5.6, 5.6), ALERT, None);
    }
    d.px
}

/// The gear that opens Settings, in white so the screen can give it a color.
pub fn gear(size: u32) -> Pixmap {
    let mut p = Pixmap::new(size.max(8), size.max(8)).expect("a size above zero");
    let c = p.width() as f32 / 2.;
    let mut b = PathBuilder::new();
    let teeth = 8;
    for i in 0..teeth {
        // each tooth: up the side, across the top, down, then along the rim to the next
        for (turn, r) in [(-0.30, 0.70), (-0.19, 0.97), (0.19, 0.97), (0.30, 0.70)] {
            let a = (i as f32 + turn) * std::f32::consts::TAU / teeth as f32;
            let (x, y) = (c + c * r * a.sin(), c - c * r * a.cos());
            if b.is_empty() { b.move_to(x, y) } else { b.line_to(x, y) }
        }
    }
    b.close();
    b.push_circle(c, c, c * 0.32);
    let mut paint = Paint::default(); paint.set_color_rgba8(255, 255, 255, 255); paint.anti_alias = true;
    if let Some(path) = b.finish() { p.fill_path(&path, &paint, FillRule::EvenOdd, Transform::identity(), None) }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eyes_differ_where_it_matters() {
        for theme in 0..4 { for light in [false, true] { for size in [16, 20, 24, 32] {
            let all: Vec<_> = [Eye::AWAY, Eye::YOU, Eye::HUSH, Eye::BROKEN].iter().map(|e| eye(size, theme, light, *e).data().to_vec()).collect();
            for a in 0..4 { for b in a + 1..4 { assert_ne!(all[a], all[b]) } }
        } } }
    }
    /// Writes pictures to look at: SIDE_EYE_SHOTS=folder cargo test pictures
    #[test]
    fn pictures() {
        let Some(dir) = std::env::var_os("SIDE_EYE_SHOTS").map(std::path::PathBuf::from) else { return };
        let mut sheet = Pixmap::new(6 * 200, 4 * 200 + 160).unwrap();
        for t in 0..4 { for (i, l) in [Look::Bored, Look::Smirk, Look::Flat, Look::Pleased, Look::Asleep, Look::Alarmed].iter().enumerate() {
            sheet.draw_pixmap(i as i32 * 200, t as i32 * 200, draw(190, t, l.pose()).as_ref(), &Default::default(), Transform::identity(), None);
        } }
        for (row, light) in [false, true].into_iter().enumerate() {
            let bg = if light { 0xeeeff2 } else { 0x1d2026 };
            sheet.fill_rect(Rect::from_xywh(0., 800. + row as f32 * 80., 1200., 80.).unwrap(), &Pen::paint(bg), Transform::identity(), None);
            for (i, e) in [Eye::AWAY, Eye::YOU, Eye::HUSH, Eye::BROKEN].iter().enumerate() { for (j, s) in [16, 20, 24, 32].iter().enumerate() {
                let one = eye(*s, 0, light, *e);
                sheet.draw_pixmap(i as i32 * 290 + j as i32 * 66 + 10, 808 + row as i32 * 80, one.as_ref(), &Default::default(), Transform::identity(), None);
                if j == 0 { sheet.draw_pixmap((i as i32 * 290 + 10) / 2, (838 + row as i32 * 80) / 2, one.as_ref(), &Default::default(), Transform::from_scale(2., 2.), None); }
            } }
        }
        // the pictures that become side-eye.ico
        for n in [16, 20, 24, 32, 48, 64, 256] { if n < 32 { eye(n, 0, true, Eye::AWAY) } else { draw(n, 0, Look::Smirk.pose()) }.save_png(dir.join(format!("icon-{n}.png"))).unwrap() }
        sheet.save_png(dir.join("faces.png")).unwrap();
    }
}
