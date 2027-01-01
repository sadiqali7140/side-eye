#![windows_subsystem = "windows"]
#![allow(clippy::too_many_arguments)]
mod app; mod apps; mod cece; mod clock; mod face; mod fit; mod history; mod motion; mod recorder; mod seal; mod settings; mod sound; mod store; mod sys; mod totals; mod tracker; mod tray; mod update; mod win;
slint::include_modules!();

use app::{App, View, image};
use face::Eye;
use motion::{EyeMover, Mover};
use recorder::Shared;
use settings::Settings;
use slint::ComponentHandle;
use slint::platform::Key;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use store::Store;
use tracker::Tracker;
use tray::{TRAY_MESSAGE, Tray};
use win::{EVENTS, Event, PointerKind, Surface, tell};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::{NIN_POPUPCLOSE, NIN_POPUPOPEN, NIN_SELECT};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const NIN_KEYSELECT: u32 = NIN_SELECT | 1;
const SHOW: u32 = WM_APP + 2;
const GAP: f32 = 12.;
/// How long the pointer may be off both the eye and the card.
const GRACE: Duration = Duration::from_millis(250);
/// How long the pointer has to rest on the eye before the card comes, so passing over it does nothing.
const REST: Duration = Duration::from_millis(400);

enum Open { None, Card(Card, Surface), Panel(Panel, Surface), Menu(Menu, Surface) }
impl Open {
    fn surface(&mut self) -> Option<&mut Surface> { match self { Open::None => None, Open::Card(_, s) | Open::Panel(_, s) | Open::Menu(_, s) => Some(s) } }
    fn is(&mut self, id: isize) -> bool { self.surface().is_some_and(|s| s.hwnd as isize == id) }
}
type Acts = Rc<RefCell<Vec<Act>>>;
enum Act { Do(String, i32), Look(String), Color }

struct Side { app: App, shared: Arc<Shared>, tray: Tray, eye: EyeMover, open: Open, acts: Acts, off: Option<Instant>, closed: Instant, openings: cece::Openings, minute: Instant, unseen: bool, quit: bool, swap: Option<(Instant, Option<usize>)>, dice: u64, next: Option<semver::Version>, resting: Option<Instant>, trimmed: clock::Day, asked: bool }

fn main() {
    if let Some(code) = update::asked() { std::process::exit(code) }
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let quiet = std::env::args().any(|a| a == "--quiet");
    // a second copy only asks the first one to open
    let lock = unsafe { CreateMutexW(std::ptr::null(), 0, sys::wide(&format!("Local\\{}", sys::hub())).as_ptr()) };
    if !lock.is_null() && unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe { let first = FindWindowW(sys::wide(&sys::hub()).as_ptr(), std::ptr::null()); if !first.is_null() { AllowSetForegroundWindow(ASFW_ANY); PostMessageW(first, SHOW, 0, 0); } }
        return;
    }
    std::panic::set_hook(Box::new(|p| sys::note(&format!("panic {}", p.location().map(|l| format!("{}:{}", l.file().rsplit(['/', '\\']).next().unwrap_or(""), l.line())).unwrap_or_default()))));
    win::Host::start();
    sys::register(sys::SURFACE_CLASS, Some(win::surface_proc));
    sys::register(&sys::hub(), Some(hub));
    let hwnd = unsafe { CreateWindowExW(WS_EX_TOOLWINDOW, sys::wide(&sys::hub()).as_ptr(), sys::wide("Side-eye").as_ptr(), WS_POPUP, 0, 0, 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), sys::instance(), std::ptr::null()) };

    let (store, trouble) = match Store::open(&store::default_path()) { Ok(s) => (Some(s), None), Err(t) => { sys::note(&format!("open-{t:?}")); (None, Some(t)) } };
    let set = store.as_ref().map(Settings::load).unwrap_or(Settings { welcomed: true, ..Default::default() });
    let tracker = Arc::new(Mutex::new(Tracker::new(store, set.limits(), clock::now())));
    let shared = Shared::new(tracker.clone(), set.sites);
    shared.start();
    let still = sys::still();
    let app = App { tracker, trouble, tried: false, view: View::Today, from: View::Today, week: 0, month: 0, asking: false, erased: None, held_app: None, held_day: None, held_row: None, answer: -1, startup: sys::starts_with_windows(), update: update::Updater::new(), still, mover: Mover::new(), clock: None, set };
    let mut side = Side { app, shared, tray: Tray::new(hwnd), eye: EyeMover::new(Eye::AWAY), open: Open::None, acts: Rc::default(), off: None, closed: Instant::now(), openings: Default::default(), minute: Instant::now(), unseen: false, quit: false, swap: None, dice: clock::now() as u64 ^ (std::process::id() as u64) << 32, next: None, resting: None, trimmed: 0, asked: false };
    side.app.mover.still = still; side.eye.still = still;
    side.eye = EyeMover::new(side.eye_pose()); side.eye.still = still;
    side.unseen = side.app.remark().is_some_and(|r| !r.seen);
    side.icon();
    sys::show_version(update::VERSION);
    if side.app.first_launch() || !quiet { side.show_panel(true) }
    side.run();
    side.shared.stop();
    if let Some(v) = side.next.take() {
        let open = side.asked;
        // the next copy needs the data file, the place by the clock and the lock
        side.app.lock().store = None;
        drop(side);
        unsafe { DestroyWindow(hwnd); if !lock.is_null() { CloseHandle(lock); } }
        update::hand_over(&v, open);
    }
}

unsafe extern "system" fn hub(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    static BACK: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    let back = *BACK.get_or_init(|| unsafe { RegisterWindowMessageW(sys::wide("TaskbarCreated").as_ptr()) });
    match msg {
        TRAY_MESSAGE => tell(Event::Tray((l & 0xffff) as u32)),
        SHOW => tell(Event::ShowPanel),
        update::UPDATE_NEWS => tell(Event::UpdateNews),
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE | WM_THEMECHANGED => tell(Event::SettingsChanged),
        WM_ENDSESSION if w != 0 => tell(Event::Ending),
        WM_CLOSE => tell(Event::Ending),
        m if m == back => tell(Event::TaskbarBack),
        _ => return unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
    0
}

impl Side {
    fn roll(&mut self) -> impl FnMut(usize) -> usize + use<> {
        let mut s = self.dice; self.dice = self.dice.wrapping_mul(6364136223846793005).wrapping_add(12345);
        move |n| { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 33) as usize % n.max(1) }
    }
    fn eye_pose(&self) -> Eye {
        if self.app.trouble.is_some() { Eye::BROKEN } else if self.app.set.hush { Eye::HUSH } else if self.unseen || !matches!(self.open, Open::None | Open::Menu(..)) { Eye::YOU } else { Eye::AWAY }
    }
    fn icon(&mut self) {
        self.eye.set(self.eye_pose());
        let tip = if self.app.trouble.is_some() { "Side-eye: nothing is being recorded" } else if self.app.set.hush { "Side-eye, hushed" } else if self.unseen { "Side-eye: Cece has something to say" } else { "Side-eye" };
        self.tray.show(self.eye.now(), self.app.set.color, tip);
    }

    /// One turn: what Windows said, what was clicked, what moved. Then sleep until something is due.
    fn run(&mut self) {
        loop {
            let mut m: MSG = unsafe { std::mem::zeroed() };
            while unsafe { PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 { if m.message == WM_QUIT { return } unsafe { DispatchMessageW(&m) }; }
            slint::platform::update_timers_and_animations();
            let events: Vec<Event> = EVENTS.with(|e| std::mem::take(&mut *e.borrow_mut()));
            for e in events { self.event(e) }
            let acts: Vec<Act> = std::mem::take(&mut *self.acts.borrow_mut());
            for a in acts { self.act(a) }
            if self.quit { return }
            let busy = self.frame();
            let wait = if busy { 8 } else {
                let mut w = Duration::from_secs(60).saturating_sub(self.minute.elapsed());
                if let Some(s) = slint::platform::duration_until_next_timer_update() { w = w.min(s) }
                if !matches!(self.open, Open::None | Open::Menu(..)) { w = w.min(self.app.mover.due().saturating_duration_since(Instant::now())) }
                if matches!(self.open, Open::Card(..)) || self.stray() { w = w.min(Duration::from_millis(60)) }
                if let Some(t) = self.resting { w = w.min((t + REST).saturating_duration_since(Instant::now())) }
                w.as_millis() as u32 + 1
            };
            unsafe { MsgWaitForMultipleObjectsEx(0, std::ptr::null(), wait, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
        }
    }

    fn frame(&mut self) -> bool {
        let now = Instant::now();
        if now.duration_since(self.minute) >= Duration::from_secs(60) { self.minute = now; self.every_minute() }
        let mut busy = self.eye.tick(now);
        self.icon();
        self.rested(now);
        self.watch_pointer(now);
        self.swap_perch(now);
        let moving = !matches!(self.open, Open::None | Open::Menu(..)) && { let before = self.app.mover.pose(); let on = self.app.mover.tick(now); if before != self.app.mover.pose() { self.paint_face() } on };
        busy |= moving || self.swap.is_some();
        let open = &mut self.open;
        // a surface is as tall as what is on it, and always stands on the taskbar
        let grew = match open {
            Open::Card(c, s) => s.size(300., c.get_wanted()), Open::Panel(p, s) => s.size(340., p.get_wanted()), Open::Menu(m, s) => s.size(176., m.get_wanted()), Open::None => false,
        };
        if grew { self.place() }
        if let Some(s) = self.open.surface() { s.draw(); busy |= s.moving() }
        busy
    }
    fn paint_face(&mut self) {
        match &self.open {
            Open::Card(c, s) => c.global::<Cece>().set_face(self.app.face(84., s.scale)),
            Open::Panel(p, s) => p.global::<Cece>().set_face(self.app.face(self.app.face_size(false), s.scale)),
            _ => {}
        }
    }

    /// Opens the card once the pointer has stayed on the eye long enough.
    fn rested(&mut self, now: Instant) {
        let Some(t) = self.resting else { return };
        let p = sys::cursor();
        // a tray icon under the arrow has no place of its own; then Windows says when the pointer leaves
        let on = self.tray.place().is_none_or(|r| p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom);
        if !on { self.resting = None } else if now.duration_since(t) >= REST { self.resting = None; self.show_card() }
    }
    /// The card closes when the pointer has left both it and the eye.
    fn watch_pointer(&mut self, now: Instant) {
        let card = matches!(self.open, Open::Card(..));
        let stray = !card && self.stray();
        let Some(s) = self.open.surface() else { self.off = None; return };
        if !card && !stray { return }
        let p = sys::cursor();
        let near = s.contains(p.x, p.y) || self.tray.place().is_some_and(|r| p.x >= r.left - 2 && p.x < r.right + 2 && p.y >= r.top - 2 && p.y < r.bottom + 2);
        if stray { if !near && unsafe { GetAsyncKeyState(VK_LBUTTON as i32) } < 0 { self.close() } return }
        if near { self.off = None } else if now.duration_since(*self.off.get_or_insert(now)) >= GRACE { self.close() }
    }
    /// Windows can refuse to give the panel the keyboard; then a click elsewhere has to be noticed another way.
    fn stray(&mut self) -> bool { let front = unsafe { GetForegroundWindow() }; self.open.surface().is_some_and(|s| s.hwnd != front) }
    fn place(&mut self) {
        let icon = self.tray.place();
        let at = icon.map_or_else(sys::cursor, |r| POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 });
        let (work, _) = sys::screen(at);
        let corner = matches!(self.open, Open::Panel(..));
        let Some(s) = self.open.surface() else { return };
        let gap = (GAP * s.scale) as i32;
        let x = if corner { work.right - s.w - gap } else { (at.x - s.w / 2).clamp(work.left + gap, (work.right - s.w - gap).max(work.left + gap)) };
        // a hidden taskbar leaves the whole screen as room, so stay above the icon itself
        let floor = icon.filter(|r| r.top > (work.top + work.bottom) / 2).map_or(work.bottom, |r| work.bottom.min(r.top + if r.top < work.bottom { 0 } else { r.bottom }));
        s.place(x, (floor - s.h - gap).max(work.top + gap / 2));
    }

    fn wire(&self, g: Cece<'_>) {
        let a = self.acts.clone(); g.on_act(move |w, n| a.borrow_mut().push(Act::Do(w.to_string(), n)));
        let a = self.acts.clone(); g.on_look(move |w| a.borrow_mut().push(Act::Look(w.to_string())));
        let a = self.acts.clone(); g.on_next_color(move || a.borrow_mut().push(Act::Color));
    }
    /// Every touch makes the same soft sound, whether or not there is a button under it.
    fn tap(&self) { if self.app.set.sounds { sound::tap() } }
    fn scale(&self) -> f32 { sys::screen(self.tray.place().map_or_else(sys::cursor, |r| POINT { x: r.left, y: r.top })).1 }
    fn trouble(&mut self) {
        if self.shared.dead.load(Relaxed) { self.app.trouble = Some(store::Trouble::Stopped); return }
        let t = self.app.lock();
        let found = t.trouble(clock::now()); let ready = t.store.is_some();
        drop(t);
        if ready { self.app.trouble = found }
    }

    /// Call before anything is drawn.
    fn opening(&mut self) { if self.openings.open(Instant::now()) { let mut dice = self.roll(); self.app.joke_for_opening(&mut dice) } }
    fn show_card(&mut self) {
        if !matches!(self.open, Open::None) { return }
        self.shared.flush(); self.trouble(); self.opening();
        let Ok(c) = Card::new() else { return };
        self.wire(c.global::<Cece>());
        let _ = c.show();
        self.app.fill_card(&c);
        let l = self.app.look(); self.app.mover.arrive(l);
        let Some(s) = Surface::new(self.scale(), 20., true, "Side-eye, today") else { return };
        self.open = Open::Card(c, s);
        self.reveal(false);
        self.seen();
    }
    fn show_panel(&mut self, reset: bool) {
        self.close();
        self.shared.flush(); self.trouble(); self.opening();
        if reset { self.app.open_at() }
        let Ok(p) = Panel::new() else { return };
        self.wire(p.global::<Cece>());
        let _ = p.show();
        let scale = self.scale();
        let eye = |e| image(&face::eye((24. * scale) as u32, self.app.set.color, false, e));
        p.set_gear(image(&face::gear((18. * scale).round() as u32)));
        p.set_eye_away(eye(Eye::AWAY)); p.set_eye_you(eye(Eye::YOU));
        self.app.fill_panel(&p);
        let l = self.app.look(); self.app.mover.arrive(l);
        let Some(s) = Surface::new(scale, 20., false, "Side-eye") else { return };
        self.open = Open::Panel(p, s);
        self.reveal(true);
        if let Open::Panel(p, _) = &self.open { if !self.app.first_launch() { p.invoke_focus_tab() } }
        self.seen();
    }
    fn show_menu(&mut self) {
        self.close();
        let Ok(m) = Menu::new() else { return };
        self.wire(m.global::<Cece>());
        let _ = m.show();
        self.app.fill_menu(&m);
        let Some(s) = Surface::new(self.scale(), 16., false, "Side-eye menu") else { return };
        self.open = Open::Menu(m, s);
        self.reveal(true);
    }
    fn reveal(&mut self, active: bool) {
        self.paint_face();
        match &mut self.open { Open::Card(c, s) => { s.size(300., c.get_wanted()); } Open::Panel(p, s) => { s.size(340., p.get_wanted()); } Open::Menu(m, s) => { s.size(176., m.get_wanted()); } Open::None => {} }
        self.place();
        let still = self.app.still;
        if let Some(s) = self.open.surface() { s.show(still, active) }
        match &self.open { Open::Card(c, _) => c.set_arrive(true), Open::Panel(p, _) => p.set_arrive(true), _ => {} }
    }
    fn seen(&mut self) {
        if !self.unseen { return }
        self.unseen = false;
        if let Some(s) = &self.app.lock().store { s.see_remarks() }
    }
    fn close(&mut self) {
        if matches!(self.open, Open::None) { return }
        if !matches!(self.open, Open::Menu(..)) { self.openings.close(Instant::now()) }
        self.app.asking = false;
        self.open = Open::None; self.off = None; self.swap = None; self.closed = Instant::now(); self.app.tried = false;
    }
    /// Puts new numbers on whatever is open.
    fn refresh(&mut self) {
        match &self.open { Open::Panel(p, _) => { let p = p.clone_strong(); self.app.fill_panel(&p) } Open::Card(c, _) => self.app.fill_card(c), Open::Menu(m, _) => self.app.fill_menu(m), Open::None => {} }
        let l = self.app.look(); self.app.mover.set(l);
        self.paint_face();
    }

    fn every_minute(&mut self) {
        self.trouble();
        self.speak();
        // yesterday's line is gone, so she has nothing to turn around for
        if self.unseen && self.app.remark().is_none() { self.unseen = false }
        if !matches!(self.open, Open::None | Open::Menu(..)) { self.shared.flush(); self.refresh() }
        // once a day, and a minute after starting
        let today = self.app.today();
        if self.trimmed != today { self.trimmed = today; if let Some(s) = &self.app.lock().store { if s.trim(today).is_err() { sys::note("trim-failed") } } }
        self.update(false);
    }
    /// Looks for a new version when it is time, and moves to one that is ready while nobody is looking.
    fn update(&mut self, now: bool) {
        if !self.app.set.updates { return }
        if let update::State::Ready(v) = self.app.update.state() {
            if matches!(self.open, Open::None) && sys::idle() >= 60 { self.next = Some(v); self.quit = true }
            return
        }
        let Some(skip) = self.app.lock().store.as_ref().map(update::skipped) else { return };
        self.app.update.check(now, skip, self.tray.hwnd as isize);
    }
    fn speak(&mut self) {
        if sys::idle() > 60 { return }
        let mut dice = self.roll();
        let said = self.app.speak(&mut dice);
        // if you are already looking at her, the line simply appears
        if said { self.unseen = matches!(self.open, Open::None | Open::Menu(..)); if !self.unseen { if let Some(s) = &self.app.lock().store { s.see_remarks() } let l = self.app.look(); self.app.mover.set(l) } }
    }

    fn event(&mut self, e: Event) {
        match e {
            Event::Pointer(id, kind, x, y) if self.open.is(id) => { if kind == PointerKind::Down { self.tap(); self.keys(false) } if let Some(s) = self.open.surface() { s.pointer(kind, x, y) } }
            Event::Wheel(id, by, x, y) if self.open.is(id) => if let Some(s) = self.open.surface() { s.wheel(by, x, y) },
            Event::Left(id) if self.open.is(id) => if let Some(s) = self.open.surface() { s.left() },
            Event::Key(id, vk, down, held) if self.open.is(id) => self.key(vk, down, held),
            Event::Active(id, false) if self.open.is(id) && !matches!(self.open, Open::Card(..)) => self.close(),
            Event::Scale(id) if self.open.is(id) => match self.open { Open::Panel(..) => self.show_panel(false), _ => self.close() },
            Event::Tray(what) => self.tray_event(what),
            Event::TaskbarBack => { self.tray.again(); self.icon() }
            Event::SettingsChanged => { let s = sys::still(); self.app.still = s; self.app.mover.still = s; self.eye.still = s; self.icon() }
            Event::ShowPanel => self.show_panel(true),
            Event::UpdateNews => if self.app.view == View::Settings && matches!(self.open, Open::Panel(..)) { self.refresh() },
            Event::Ending => self.quit = true,
            _ => {}
        }
    }
    fn tray_event(&mut self, what: u32) {
        match what {
            NIN_POPUPOPEN => { self.resting.get_or_insert(Instant::now()); return }
            NIN_POPUPCLOSE => { self.resting = None; return }
            NIN_SELECT | NIN_KEYSELECT | WM_CONTEXTMENU => { self.tap(); self.resting = None }
            _ => {}
        }
        match what {
            NIN_SELECT | NIN_KEYSELECT => {
                // the click that closed the panel by taking its focus must not open it again
                let just = self.closed.elapsed() < Duration::from_millis(350);
                match self.open { Open::Panel(..) => self.close(), Open::None if just => {} _ => self.show_panel(true) }
            }
            WM_CONTEXTMENU => if !matches!(self.open, Open::Menu(..)) { self.show_menu() },
            _ => {}
        }
    }

    fn keys(&mut self, on: bool) {
        match &self.open { Open::Panel(p, _) => p.global::<Cece>().set_keys(on), Open::Menu(m, _) => m.global::<Cece>().set_keys(on), _ => {} }
    }
    fn key(&mut self, vk: u16, down: bool, held: bool) {
        let ctrl = unsafe { GetKeyState(VK_CONTROL as i32) } < 0;
        let back = unsafe { GetKeyState(VK_SHIFT as i32) } < 0;
        if down && vk == VK_ESCAPE { return if self.app.asking { self.ask(false) } else if self.app.view == View::Settings && matches!(self.open, Open::Panel(..)) && !self.app.first_launch() { self.turn(-1); self.focus_tab() } else { self.close() } }
        if down { self.keys(true) }
        // Ctrl+Tab, Page Up and Page Down go from view to view
        let turn = match vk { VK_TAB if ctrl => if back { -1 } else { 1 }, VK_NEXT => 1, VK_PRIOR => -1, _ => 0 };
        if turn != 0 && !ctrl && self.app.view == View::Settings { if let (true, Open::Panel(p, _)) = (down, &self.open) { let g = p.global::<Cece>(); g.set_paged(g.get_paged() + turn) } return }
        if turn != 0 { if down && matches!(self.open, Open::Panel(..)) && !self.app.first_launch() { let at = if self.app.view == View::Settings { self.app.from } else { self.app.view }; self.turn((at as i32 + turn).rem_euclid(3)); self.focus_tab() } return }
        let (k, times): (slint::SharedString, u32) = match vk {
            VK_TAB if back => (Key::Backtab.into(), 1), VK_TAB | VK_RIGHT => (Key::Tab.into(), 1), VK_LEFT => (Key::Backtab.into(), 1),
            // a week up or down in the calendar
            VK_DOWN => (Key::Tab.into(), self.row()), VK_UP => (Key::Backtab.into(), self.row()),
            VK_RETURN => (Key::Return.into(), 1), VK_SPACE => (" ".into(), 1), _ => return,
        };
        if matches!(vk, VK_RETURN | VK_SPACE) { if held { return } if down { self.tap() } }
        if let Some(s) = self.open.surface() { for _ in 0..times { s.key(k.clone(), down) } }
    }
    fn row(&self) -> u32 { match &self.open { Open::Panel(p, _) if self.app.view == View::Month && p.global::<Cece>().get_hint().contains(':') => 7, _ => 1 } }

    /// The question before erasing. She leaves her place by the joke and comes up behind it.
    fn ask(&mut self, on: bool) {
        self.app.asking = on;
        if let Open::Panel(p, _) = &self.open { p.global::<Cece>().set_asking(on); p.set_erase(on as i32); p.global::<Cece>().set_duck(0.) }
        let l = self.app.look(); self.app.mover.set(l);
        self.paint_face();
    }
    fn focus_tab(&self) { if let Open::Panel(p, _) = &self.open { p.invoke_focus_tab() } }
    /// 0 to 2 are the tabs, 3 is Settings, and -1 goes back from there.
    fn turn(&mut self, to: i32) {
        self.app.asking = false;
        if self.app.view != View::Settings { self.app.from = self.app.view }
        let to = if to < 0 { self.app.from as i32 } else { to };
        self.app.view = [View::Today, View::Week, View::Month, View::Settings][to.clamp(0, 3) as usize];
        self.app.held_day = None; self.app.held_app = None; self.app.held_row = None;
        if let Open::Panel(p, _) = &self.open { p.global::<Cece>().set_asking(false); p.set_erase(0); p.global::<Cece>().set_hint("".into()); p.global::<Cece>().set_duck(0.) }
        self.shared.flush(); self.refresh();
    }
    /// She drops behind one day and comes up behind another.
    fn swap_perch(&mut self, now: Instant) {
        let Some((at, to)) = self.swap else { return };
        let ms = now.duration_since(at).as_secs_f32() * 1000.;
        let Open::Panel(p, _) = &self.open else { self.swap = None; return };
        if ms < 90. && !self.app.still { return p.set_sink(ms / 90.) }
        if self.app.held_day != to { self.app.held_day = to; let p = p.clone_strong(); self.app.fill_panel(&p) }
        let k = ((ms - 90.) / 150.).min(1.);
        if k >= 1. || self.app.still { p.set_sink(0.); self.swap = None } else { p.set_sink((1. - k).powi(3)) }
    }

    fn act(&mut self, a: Act) {
        let (what, n) = match a {
            Act::Color => ("color".to_string(), (self.app.set.color as i32 + 1) % 4),
            Act::Look(w) => { let w = self.app.toward(&w); self.app.mover.react(&w); return }
            Act::Do(w, n) => (w, n),
        };
        match what.as_str() {
            "view" => { self.turn(n); if n < 0 || n == 3 { self.focus_tab() } }
            "card" => {
                self.show_panel(true);
                if n >= 0 && self.app.view == View::Today { let key = { let d = self.app.today(); let t = self.app.lock(); t.store.as_ref().and_then(|s| s.sessions(d, d).ok()).map(|v| totals::by_app(&v, None)).and_then(|v| v.get(n as usize).map(|a| a.key.clone())) }; self.app.held_app = key; self.refresh() }
            }
            "app" => {
                let d = self.app.today();
                let key = { let t = self.app.lock(); t.store.as_ref().and_then(|s| s.sessions(d, d).ok()).map(|v| totals::by_app(&v, None)).and_then(|v| v.get(n as usize).map(|a| a.key.clone())) };
                self.app.held_app = if self.app.held_app == key { None } else { key };
                self.refresh();
            }
            "day" => {
                self.app.held_row = None;
                let lead = if self.app.view == View::Month { self.lead() } else { 0 };
                let day = (n - lead).max(0) as usize;
                let to = if self.app.held_day == Some(day) { None } else { Some(day) };
                if self.app.view == View::Week { self.swap = Some((Instant::now(), to)) } else { self.app.held_day = to; self.refresh() }
            }
            "row" => { self.app.held_day = None; self.app.held_row = if self.app.held_row == Some(n as usize) { None } else { Some(n as usize) }; self.refresh() }
            "go" => { if self.app.view == View::Week { self.app.week = (self.app.week + n).min(0) } else { self.app.month = (self.app.month + n).min(0) } self.app.held_day = None; self.app.held_row = None; self.refresh() }
            "color" => { self.app.set.color = n.clamp(0, 3) as usize; self.changed() }
            "level" => { self.app.set.level = n.clamp(0, 2) as u8; self.changed() }
            "less" | "more" => { self.app.set.step(n as usize, if what == "less" { -1 } else { 1 }); self.changed() }
            "hush" => {
                self.app.set.hush = !self.app.set.hush; self.unseen = false;
                if matches!(self.open, Open::Menu(..)) { self.app.save_settings(); self.close() } else { self.changed() }
            }
            "sites" => { self.app.set.sites = !self.app.set.sites; self.shared.sites.store(self.app.set.sites, Relaxed); self.shared.nudge(); self.changed() }
            "startup" => { if sys::start_with_windows(!self.app.startup) { self.app.startup = !self.app.startup } self.changed() }
            "sounds" => {
                self.app.set.sounds = !self.app.set.sounds;
                self.tap();
                self.changed()
            }
            // either looks for a new version, or starts the one that is ready
            "check" => {
                if let update::State::Ready(v) = self.app.update.state() { self.next = Some(v); self.asked = true; self.quit = true; return }
                // asked for by hand, so even one that failed here before gets another go
                self.app.update.check(true, None, self.tray.hwnd as isize);
                self.refresh();
            }
            "updates" => { self.app.set.updates = !self.app.set.updates; self.update(true); self.changed() }
            // both open a window of their own, so the panel makes way
            "file" => { self.close(); history::show(&store::default_path()) }
            "copy" => { self.shared.flush(); self.close(); history::save_copy() }
            "answer" => { self.app.answer = n; self.refresh() }
            "done" => { if self.app.answer >= 0 { let on = self.app.answer == 1; if sys::start_with_windows(on) { self.app.startup = on } } self.app.set.welcomed = true; self.app.save_settings(); self.close() }
            "settings" => { self.show_panel(true); self.turn(3); if let Open::Panel(p, _) = &self.open { p.invoke_focus_tab() } }
            "erase" => {
                let ok = { let mut t = self.app.lock(); let now = clock::now(); let ok = t.store.as_ref().is_some_and(|s| s.erase().is_ok()); if ok { t.forget(now) } ok };
                self.unseen = false;
                if ok { self.app.erased = Some(self.app.today()); self.turn(0); if let Open::Panel(p, _) = &self.open { p.invoke_focus_tab() } }
                else { sys::note("erase-failed"); self.ask(false); if let Open::Panel(p, _) = &self.open { p.set_erase(3) } }
            }
            "ask" => self.ask(n == 1),
            // she only looks at you when you reach for Erase
            "reach" => if self.app.asking && !self.app.set.hush { self.app.mover.set(if n == 1 { face::Look::Flat } else { face::Look::Bored }) },
            "retry" => {
                self.app.tried = true;
                if self.shared.dead.swap(false, Relaxed) { self.shared.start() }
                let missing = self.app.lock().store.is_none();
                if missing {
                    match Store::open(&store::default_path()) {
                        Ok(s) => { let set = Settings::load(&s); { let mut t = self.app.lock(); t.limits = set.limits(); t.store = Some(s) } self.shared.sites.store(set.sites, Relaxed); self.app.set = set; self.app.trouble = None }
                        Err(t) => { sys::note(&format!("retry-{t:?}")); self.app.trouble = Some(t) }
                    }
                } else { self.app.trouble = None; self.shared.flush(); let f = self.app.lock().failing(); self.app.trouble = f }
                let l = self.app.look(); self.app.mover.set(l);
                self.refresh();
            }
            "quit" => self.quit = true,
            _ => {}
        }
    }
    fn lead(&self) -> i32 { use slint::Model; match &self.open { Open::Panel(p, _) => p.get_cells().iter().take_while(|c| c.heat == -2).count() as i32, _ => 0 } }
    fn changed(&mut self) {
        self.app.save_settings();
        let l = self.app.look(); self.app.mover.set(l);
        if let Open::Panel(p, _) = &self.open { p.global::<Cece>().set_duck(if self.app.set.hush { 8. } else { 0. }) }
        self.refresh();
    }
}
