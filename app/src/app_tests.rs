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
    App { tracker: Arc::new(Mutex::new(tracker)), set, trouble: None, tried: false, view: View::Today, from: View::Today, week: 0, month: 0, asking: false, erased: None, held_app: None, held_day: None, held_row: None, answer: -1, startup: false, update: crate::update::Updater::new(), still: true, mover: Mover::new(), clock: Some(now) }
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
    p.set_gear(image(&face::gear(36))); p.set_arrive(true);
    let tall = shoot(&p, 340., |p| p.get_wanted(), name);
    assert!(a.view == View::Settings || p.get_needs() <= 560., "{name} needs {} and would be cut off", p.get_needs());
    (p, tall)
}
#[track_caller]
fn menu(a: &App, name: &str) -> (Menu, f32) { let m = Menu::new().unwrap(); a.fill_menu(&m); let tall = shoot(&m, 176., |m| m.get_wanted(), name); (m, tall) }
fn ask(a: &mut App, name: &str) -> (Panel, f32) {
    let p = Panel::new().unwrap();
    a.mover.still = true; a.mover.look = Look::Smirk; let l = a.look(); a.mover.set(l);
    a.fill_panel(&p); p.set_gear(image(&face::gear(36))); p.set_erase(1); p.set_arrive(true); p.global::<Cece>().set_face(a.face(a.face_size(false), 2.));
    let tall = shoot(&p, 340., |p| p.get_wanted(), name);
    (p, tall)
}
fn card(a: &mut App, name: &str) -> f32 {
    let c = Card::new().unwrap();
    a.mover.still = true; a.mover.look = Look::Bored; let l = a.look(); a.mover.set(l);
    a.fill_card(&c); c.global::<Cece>().set_face(a.face(84., 2.)); c.set_arrive(true);
    shoot(&c, 300., |c| c.get_wanted(), name)
}

fn said(a: &App) -> Vec<Remark> { a.lock().store.as_ref().unwrap().remarks_since(0) }

#[test]
fn a_new_line_waits_at_each_opening() {
    let mut a = sample(None); let mut dice = |n: usize| 7 % n.max(1);
    a.joke_for_opening(&mut dice); assert!(said(&a).is_empty(), "the timer does not care about openings");
    a.set.every = 0;
    for i in 1..=20 { a.joke_for_opening(&mut dice); let r = a.remark().unwrap(); assert_eq!(said(&a).len(), i); assert!(r.seen && !r.text.contains('{'), "{}", r.text); a.clock = a.clock.map(|t| t + 40) }
    assert_eq!(said(&a).iter().map(|r| &r.line).collect::<std::collections::HashSet<_>>().len(), 20);
    // a finished week she has just announced is not talked over
    a.lock().store.as_ref().unwrap().add_remark("w", "week_ready", "Your week's ready.", a.now(), a.today()).unwrap();
    a.joke_for_opening(&mut dice); assert_eq!(a.remark().unwrap().trigger, "week_ready");
    a.open_at(); assert!(a.view == View::Week && a.week == -1);
    a.lock().store.as_ref().unwrap().see_remarks();
    a.joke_for_opening(&mut dice); assert_ne!(a.remark().unwrap().trigger, "week_ready");
    let n = said(&a).len();
    a.set.hush = true; a.joke_for_opening(&mut dice); a.set.hush = false;
    a.trouble = Some(Trouble::Unreadable); a.joke_for_opening(&mut dice);
    assert_eq!(said(&a).len(), n, "hushed or broken, she says nothing");
}
#[test]
fn the_minute_brings_jokes_only_on_the_timer() {
    let mut a = sample(None); let mut dice = |n: usize| 7 % n.max(1);
    let t0 = a.now();
    { let mut t = a.lock(); t.focus(Some(ident("Figma", "design")), t0, t0); t.tick(t0 + 5, t0 + 5); }
    for t in ["month_ready", "week_ready"] { assert!(a.speak(&mut dice)); assert_eq!(a.remark().unwrap().trigger, t, "what has finished comes first") }
    let mut heard = 0;
    for m in 1..=180 { a.clock = Some(t0 + m * 60); if a.speak(&mut dice) { heard += 1; assert!(!a.remark().unwrap().seen, "her eye has something to turn for") } }
    assert_eq!(heard, 3, "every hour");
    a.set.every = 0;
    for m in 181..=600 { a.clock = Some(t0 + m * 60); assert!(!a.speak(&mut dice)) }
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
        a.asking = true; let (p, t2) = ask(&mut a, &format!("{n}-ask")); assert_eq!(t, t2, "the question does not move anything"); assert_eq!(p.get_erase(), 1); a.asking = false;
    }
    // every other state, once
    let mut a = sample(None);
    let (m, t) = menu(&a, "x-menu"); assert_eq!((m.get_ready().as_str(), t), ("", 110.));
    a.update.put(crate::update::State::Ready(semver::Version::new(9, 10, 11)));
    let (m, t) = menu(&a, "x-menu-update"); assert_eq!((m.get_ready().as_str(), t), ("9.10.11", 144.));
    a.update.put(crate::update::State::Waiting);
    tallest.push(("quiet card".into(), card(&mut a, "x-quiet-card"))); tallest.push(("quiet".into(), panel(&mut a, "x-quiet").1));
    a.held_app = Some("youtube".into()); let (p, _) = panel(&mut a, "x-held"); assert_eq!((p.get_chosen(), p.get_held().as_str()), (1, "14 visits, longest 5m"));
    a.held_app = None; a.view = View::Week; tallest.push(("this week".into(), panel(&mut a, "x-week-now").1));
    a.week = -1; a.held_day = Some(0); let (p, _) = panel(&mut a, "x-week-held"); assert_eq!(p.get_perch(), 0); a.held_day = None;
    a.week = -4; let (p, t) = panel(&mut a, "x-week-empty"); assert_eq!(p.get_note(), "The PC was off, or nobody touched it."); tallest.push(("empty week".into(), t));
    a.view = View::Month; a.month = -1; a.week = 0; tallest.push(("month before".into(), panel(&mut a, "x-month-before").1));
    a.view = View::Settings; a.set.sites = false; tallest.push(("sites off".into(), panel(&mut a, "x-settings-sites").1));
    for (i, want) in ["Every time I open it", "Every 30 minutes", "Every hour", "Every 2 hours", "Every 3 hours"].iter().enumerate() {
        a.set.every = i; let (p, t) = panel(&mut a, &format!("x-every-{i}")); tallest.push((format!("every {i}"), t));
        assert_eq!((p.get_limits().row_data(3).unwrap().as_str(), p.get_ends().row_data(3).unwrap()), (*want, [-1, 0, 0, 0, 1][i]));
    }
    a.set.every = 2;
    {
        // the whole page can be reached: with the wheel, with Page Down, and it stops at both ends
        use slint::platform::WindowEvent;
        let (p, _) = panel(&mut a, "x-settings-top"); let g = p.global::<Cece>();
        assert!(g.get_most() > 20., "there is more below: {}", g.get_most());
        let wheel = |by: f32| { p.window().dispatch_event(WindowEvent::PointerScrolled { position: slint::LogicalPosition::new(150., 300.), delta_x: 0., delta_y: by }); slint::platform::update_timers_and_animations() };
        wheel(-72.); assert!(g.get_down() > 0., "the wheel moves it"); for _ in 0..20 { wheel(-72.) } assert_eq!(g.get_down(), g.get_most());
        p.set_updates_note("1.3.0, up to date".into()); p.set_updates_act("Check now".into());
        shoot(&p, 340., |p| p.get_wanted(), "x-settings-bottom");
        for _ in 0..20 { wheel(72.) } assert_eq!(g.get_down(), 0.);
        g.set_paged(g.get_paged() + 1); slint::platform::update_timers_and_animations(); assert_eq!(g.get_down(), g.get_most());
    }
    a.set.hush = true; tallest.push(("hush settings".into(), panel(&mut a, "x-settings-hush").1));
    a.view = View::Today; panel(&mut a, "x-hush"); card(&mut a, "x-hush-card"); a.set.hush = false;
    a.trouble = Some(Trouble::Unreadable); tallest.push(("broken".into(), panel(&mut a, "x-broken").1)); card(&mut a, "x-broken-card"); 
    a.view = View::Settings; let (p, t) = panel(&mut a, "x-settings-broken"); tallest.push(("broken settings".into(), t)); assert!(!p.get_can_erase()); a.view = View::Today; a.trouble = None;
    a.set.welcomed = false; tallest.push(("first".into(), panel(&mut a, "x-first").1)); a.set.welcomed = true;
    let long = "Figma, 11 hours. They'll bury you with the file open and someone will still leave a comment.";
    let mut a = sample(Some(("one_app", long))); tallest.push(("long joke".into(), panel(&mut a, "x-long").1)); tallest.push(("long card".into(), card(&mut a, "x-long-card")));
    a.lock().store.as_ref().unwrap().erase().unwrap();
    let (p, _) = panel(&mut a, "x-nothing"); card(&mut a, "x-nothing-card");
    assert_eq!((p.get_mode(), p.get_say().fact.as_str()), (3, "Nothing yet."));
    a.erased = Some(a.today());
    for v in [View::Today, View::Week, View::Month] { a.view = v; let (p, _) = panel(&mut a, &format!("x-erased-{}", v as i32)); assert_eq!((p.get_say().fact.as_str(), p.get_say().lines.row_data(0).unwrap().as_str()), ("Hi.", "Have we met?")) }
    card(&mut a, "x-erased-card");
    a.erased = Some(a.today() - 1); a.view = View::Today; assert_eq!(panel(&mut a, "x-erased-later").0.get_say().fact, "Nothing yet.");
    for (k, t) in &tallest { println!("{k}: {t}") }
    for (k, t) in &tallest { let fixed = !k.contains("card") && k != "first"; assert!(if fixed { *t == 560. } else { *t <= 560. }, "{k} is {t} tall") }
}
