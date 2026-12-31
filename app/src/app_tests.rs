//! Fills a file with a made-up month, checks the numbers on screen, and can write pictures.
use super::*;
use crate::Cece;
use crate::apps::Ident;
use crate::store::{Row, Store};
use slint::platform::software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType};
use std::cell::RefCell;
use std::rc::Rc;

thread_local!(static LAST: RefCell<Option<Rc<MinimalSoftwareWindow>>> = const { RefCell::new(None) });
struct Test(std::time::Instant);
impl slint::platform::Platform for Test {
    fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> { let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer); LAST.with(|l| *l.borrow_mut() = Some(w.clone())); Ok(w) }
    fn duration_since_start(&self) -> std::time::Duration { self.0.elapsed() }
}

fn monday() -> Ts { clock::from_local(chrono::NaiveDate::from_ymd_opt(2027, 1, 18).unwrap().and_hms_opt(17, 48, 0).unwrap()) }
fn ident(n: &str, kind: &str) -> Ident { Ident { key: n.to_lowercase(), name: n.into(), kind: kind.into(), ..Default::default() } }
fn put(s: &Store, day: Day, name: &str, kind: &str, from_hour: i64, mins: i64, visits: i64) {
    let start = clock::day_start(day, 0) + from_hour * 3600;
    let mut rows: Vec<Row> = (0..visits).map(|i| Row { id: None, ident: ident(name, kind), start: start + mins * 60 * i / visits, end: start + mins * 60 * (i + 1) / visits, day, visit: true }).collect();
    s.save(&mut rows).unwrap();
}
/// The prototype's sample: today is a Monday with 6h 12m, against 4h 38m a week ago.
pub fn sample(remark: Option<(&str, &str)>) -> App {
    let s = Store::memory();
    let now = monday();
    let today = clock::day_of(now, 4);
    for (n, k, h, m, v) in [("Figma", "design", 8, 182, 3), ("YouTube", "", 12, 70, 14), ("Chrome", "", 13, 48, 63), ("Slack", "chat", 14, 37, 61), ("Notion", "notes", 15, 21, 9), ("Settings", "settings", 16, 14, 2)] { put(&s, today, n, k, h, m, v) }
    for (n, k, h, m, v) in [("Figma", "design", 8, 140, 9), ("YouTube", "", 11, 35, 4), ("Chrome", "", 12, 52, 40), ("Slack", "chat", 13, 51, 30)] { put(&s, today - 7, n, k, h, m, v) }
    for (i, m) in [396, 242, 449, 314, 53, 133].iter().enumerate() { let d = today - 6 + i as i32; put(&s, d, "Figma", "design", 8, m * 6 / 10, 4); put(&s, d, "Slack", "chat", 13, m / 10, 30); put(&s, d, "YouTube", "", 15, m * 3 / 10, 5) }
    for (i, m) in [330, 0, 95, 358, 412, 437, 489, 265, 41, 72, 0, 0, 0, 0, 0, 0, 0, 96, 154, 201, 88, 37, 118, 164, 301, 344, 318, 402, 287, 76, 109].iter().enumerate() { let d = today - 38 + i as i32; if *m > 0 && d < today - 7 { put(&s, d, "Figma", "design", 9, m * 7 / 10, 5); put(&s, d, "Slack", "chat", 15, m * 3 / 10, 22) } }
    if let Some((t, x)) = remark { s.add_remark(x, t, x, now - 600, today).unwrap() }
    let set = Settings { welcomed: true, ..Default::default() };
    let tracker = Tracker::new(Some(s), set.limits(), now);
    App { tracker: Arc::new(Mutex::new(tracker)), set, trouble: None, tried: false, view: View::Today, week: 0, month: 0, held_app: None, held_day: None, held_row: None, answer: -1, startup: false, still: true, mover: Mover::new(), clock: Some(now) }
}

fn shoot<C: ComponentHandle>(c: &C, wide: f32, wanted: impl Fn(&C) -> f32, name: &str) -> f32 {
    let scale: f32 = std::env::var("SIDE_EYE_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(2.);
    let w = LAST.with(|l| l.borrow().clone()).unwrap();
    c.show().unwrap();
    c.window().dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: scale });
    let mut tall = 0.;
    for _ in 0..2 { tall = wanted(c).ceil(); w.set_size(slint::PhysicalSize::new((wide * scale) as u32, (tall * scale) as u32)); slint::platform::update_timers_and_animations(); }
    let (pw, ph) = ((wide * scale) as usize, (tall * scale) as usize);
    let mut px = vec![PremultipliedRgbaColor::default(); pw * ph];
    w.request_redraw();
    w.draw_if_needed(|r| { r.render(&mut px, pw); });
    if let Some(dir) = std::env::var_os("SIDE_EYE_SHOTS") {
        let mut out = tiny_skia::Pixmap::new(pw as u32 + 48, ph as u32 + 48).unwrap();
        out.fill(tiny_skia::Color::from_rgba8(12, 13, 16, 255));
        let bytes: Vec<u8> = px.iter().flat_map(|p| [p.red, p.green, p.blue, p.alpha]).collect();
        out.draw_pixmap(24, 24, tiny_skia::PixmapRef::from_bytes(&bytes, pw as u32, ph as u32).unwrap(), &Default::default(), Default::default(), None);
        out.save_png(std::path::Path::new(&dir).join(format!("{name}.png"))).unwrap();
    }
    tall
}
fn panel(a: &mut App, name: &str) -> (Panel, f32) {
    let p = Panel::new().unwrap();
    a.mover.still = true; a.mover.look = Look::Bored; let l = a.look(); a.mover.set(l); 
    a.fill_panel(&p);
    let g = p.global::<Cece>(); g.set_face(a.face(a.face_size(false), 2.));
    p.set_eye_away(image(&face::eye(48, a.set.color, false, face::Eye::AWAY))); p.set_eye_you(image(&face::eye(48, a.set.color, false, face::Eye::YOU)));
    p.set_arrive(true);
    let tall = shoot(&p, 340., |p| p.get_wanted(), name);
    (p, tall)
}
fn card(a: &mut App, name: &str) -> f32 {
    let c = Card::new().unwrap();
    a.mover.still = true; a.mover.look = Look::Bored; let l = a.look(); a.mover.set(l);
    a.fill_card(&c); c.global::<Cece>().set_face(a.face(84., 2.)); c.set_arrive(true);
    shoot(&c, 300., |c| c.get_wanted(), name)
}

#[test]
fn every_screen() {
    use slint::Model;
    slint::platform::set_platform(Box::new(Test(std::time::Instant::now()))).unwrap();
    let joke = Some(("long_stretch", "Three hours straight in Figma. Nobody's ever looked at me like that."));
    let mut tallest: Vec<(String, f32)> = vec![];
    for color in 0..4 {
        let mut a = sample(joke); a.set.color = color;
        let n = ["night", "green", "orange", "blue"][color];
        let mut keep = |k: &str, t: f32| tallest.push((format!("{n}-{k}"), t));
        keep("card", card(&mut a, &format!("{n}-card")));
        let (p, t) = panel(&mut a, &format!("{n}-today")); keep("today", t);
        assert_eq!(p.get_total(), "6h 12m"); assert_eq!(p.get_note(), "1h 34m more than last Monday"); assert!(p.get_jumped());
        assert_eq!((p.get_big().name.as_str(), p.get_big().time.as_str(), p.get_big().longest.as_str()), ("Figma", "3h 02m", ""));
        let r: Vec<_> = p.get_rest().iter().collect();
        assert_eq!(r.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["YouTube", "Chrome", "Slack", "Notion", "The rest"]);
        assert!(r.windows(2).all(|w| w[0].tall >= w[1].tall), "more time is never a smaller tile");
        assert_eq!(r.iter().map(|t| t.tall).sum::<f32>() + 16., 222.);
        a.view = View::Week; a.week = -1; let (p, t) = panel(&mut a, &format!("{n}-week")); keep("week", t);
        assert_eq!(p.get_label(), "11 to 17 January"); assert_eq!(p.get_perch(), 3);
        assert_eq!(p.get_bars().row_data(0).unwrap().time, "4h 38");
        a.view = View::Month; a.month = 0; let (p, t) = panel(&mut a, &format!("{n}-month")); keep("month", t);
        assert_eq!(p.get_cells().row_count(), 4 + 31);
        a.view = View::Settings; let (_, t) = panel(&mut a, &format!("{n}-settings")); keep("settings", t);
    }
    // every other state, once
    let mut a = sample(None);
    tallest.push(("quiet card".into(), card(&mut a, "x-quiet-card"))); tallest.push(("quiet".into(), panel(&mut a, "x-quiet").1));
    a.held_app = Some("youtube".into()); let (p, _) = panel(&mut a, "x-held"); assert_eq!((p.get_chosen(), p.get_held().as_str()), (1, "14 visits, longest 5m"));
    a.held_app = None; a.view = View::Week; tallest.push(("this week".into(), panel(&mut a, "x-week-now").1));
    a.week = -1; a.held_day = Some(0); let (p, _) = panel(&mut a, "x-week-held"); assert_eq!(p.get_perch(), 0); a.held_day = None;
    a.week = -4; let (p, t) = panel(&mut a, "x-week-empty"); assert_eq!(p.get_note(), "The PC was off, or nobody touched it."); tallest.push(("empty week".into(), t));
    a.view = View::Month; a.month = -1; a.week = 0; tallest.push(("month before".into(), panel(&mut a, "x-month-before").1));
    a.view = View::Settings; a.set.sites = false; tallest.push(("sites off".into(), panel(&mut a, "x-settings-sites").1));
    a.set.hush = true; tallest.push(("hush settings".into(), panel(&mut a, "x-settings-hush").1));
    a.view = View::Today; panel(&mut a, "x-hush"); card(&mut a, "x-hush-card"); a.set.hush = false;
    a.trouble = Some(Trouble::Unreadable); tallest.push(("broken".into(), panel(&mut a, "x-broken").1)); card(&mut a, "x-broken-card"); a.trouble = None;
    a.set.welcomed = false; tallest.push(("first".into(), panel(&mut a, "x-first").1)); a.set.welcomed = true;
    let long = "Figma, 11 hours. They'll bury you with the file open and someone will still leave a comment.";
    let mut a = sample(Some(("one_app", long))); tallest.push(("long joke".into(), panel(&mut a, "x-long").1)); tallest.push(("long card".into(), card(&mut a, "x-long-card")));
    a.lock().store.as_ref().unwrap().erase().unwrap(); panel(&mut a, "x-nothing"); card(&mut a, "x-nothing-card");
    for (k, t) in &tallest { println!("{k}: {t}") }
    for (k, t) in &tallest { assert!(*t <= 560., "{k} is {t} tall") }
}
