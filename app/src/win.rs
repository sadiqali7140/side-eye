//! Windows for the card, the panel and the menu: see-through corners, a soft shadow, drawn by Slint into memory.
use crate::sys::*;
use slint::platform::software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType};
use slint::platform::{Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{LogicalPosition, PhysicalSize, SharedString};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const WM_MOUSELEAVE: u32 = 0x02a3;

/// What Windows told us, kept until the main loop gets to it. Window procedures only ever add to this list.
#[derive(Debug, Clone, Copy)]
pub enum Event {
    Pointer(isize, PointerKind, i32, i32), Wheel(isize, i32, i32, i32), Left(isize), Key(isize, u16, bool, bool), Active(isize, bool), Scale(isize),
    Tray(u32), TaskbarBack, SettingsChanged, ShowPanel, UpdateNews, Ending,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PointerKind { Move, Down, Up }

thread_local! {
    pub static EVENTS: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
    static MADE: RefCell<Option<Rc<MinimalSoftwareWindow>>> = const { RefCell::new(None) };
}
pub fn tell(e: Event) { EVENTS.with(|v| if let Ok(mut v) = v.try_borrow_mut() { v.push(e) }) }

pub struct Host(Instant);
impl Host { pub fn start() { let _ = slint::platform::set_platform(Box::new(Host(Instant::now()))); } }
impl Platform for Host {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
        MADE.with(|m| *m.borrow_mut() = Some(w.clone()));
        Ok(w)
    }
    fn duration_since_start(&self) -> Duration { self.0.elapsed() }
}

const SHADOW: f32 = 22.;
const ARRIVE: f32 = 160.;

pub struct Surface {
    pub hwnd: HWND,
    slint: Rc<MinimalSoftwareWindow>,
    pub scale: f32,
    radius: f32,
    pub w: i32, pub h: i32, pad: i32,
    /// Top left of the visible part, on screen.
    pub x: i32, pub y: i32,
    px: Vec<PremultipliedRgbaColor>,
    shade: Vec<u8>,
    dc: HDC, bmp: HBITMAP, bits: *mut u32,
    born: Option<Instant>,
    dirty: bool,
    tracking: bool,
    capture: bool,
}

impl Surface {
    /// Wraps the Slint window made last. `quiet` surfaces never take the keyboard.
    pub fn new(scale: f32, radius: f32, quiet: bool, title: &str) -> Option<Surface> {
        let slint = MADE.with(|m| m.borrow_mut().take())?;
        let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | if quiet { WS_EX_NOACTIVATE } else { 0 };
        let hwnd = unsafe { CreateWindowExW(ex, wide(SURFACE_CLASS).as_ptr(), wide(title).as_ptr(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), instance(), std::ptr::null()) };
        if hwnd.is_null() { return None }
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, quiet as isize) };
        slint.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: scale });
        Some(Surface { hwnd, slint, scale, radius, w: 0, h: 0, pad: (SHADOW * scale).ceil() as i32, x: 0, y: 0, px: vec![], shade: vec![], dc: std::ptr::null_mut(), bmp: std::ptr::null_mut(), bits: std::ptr::null_mut(), born: None, dirty: true, tracking: false, capture: false })
    }
    pub fn size(&mut self, wide: f32, tall: f32) -> bool {
        let (w, h) = ((wide * self.scale).round() as i32, (tall * self.scale).ceil() as i32);
        if (w, h) == (self.w, self.h) || w < 1 || h < 1 { return false }
        (self.w, self.h) = (w, h);
        self.slint.set_size(PhysicalSize::new(w as u32, h as u32));
        self.px = vec![PremultipliedRgbaColor::default(); (w * h) as usize];
        self.shade = shadow(w, h, self.pad, self.radius * self.scale, self.scale);
        self.free();
        let (fw, fh) = (w + self.pad * 2, h + self.pad * 2);
        unsafe {
            self.dc = CreateCompatibleDC(std::ptr::null_mut());
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: fw, biHeight: -fh, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let mut bits = std::ptr::null_mut();
            self.bmp = CreateDIBSection(self.dc, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            self.bits = bits as *mut u32;
            if !self.bmp.is_null() { SelectObject(self.dc, self.bmp as _); }
        }
        // the buffer is new, so everything has to be drawn again
        self.slint.request_redraw();
        self.dirty = true;
        true
    }
    fn free(&mut self) { unsafe { if !self.dc.is_null() { DeleteDC(self.dc); } if !self.bmp.is_null() { DeleteObject(self.bmp as _); } } self.dc = std::ptr::null_mut(); self.bmp = std::ptr::null_mut(); self.bits = std::ptr::null_mut(); }

    pub fn place(&mut self, x: i32, y: i32) { if (x, y) != (self.x, self.y) { (self.x, self.y) = (x, y); self.dirty = true } }
    pub fn show(&mut self, still: bool, active: bool) {
        self.born = if still { None } else { Some(Instant::now()) };
        self.dirty = true;
        self.draw();
        unsafe {
            ShowWindow(self.hwnd, if active { SW_SHOW } else { SW_SHOWNOACTIVATE });
            SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | if active { 0 } else { SWP_NOACTIVATE });
            if active { SetForegroundWindow(self.hwnd); SetFocus(self.hwnd); }
        }
        self.slint.dispatch_event(WindowEvent::WindowActiveChanged(active));
    }
    pub fn moving(&self) -> bool { self.born.is_some() || self.slint.has_active_animations() }

    pub fn draw(&mut self) {
        if self.bits.is_null() { return }
        let w = self.w as usize;
        let mut px = std::mem::take(&mut self.px);
        let drawn = self.slint.draw_if_needed(|r| { r.render(&mut px, w); });
        self.px = px;
        if !drawn && !self.dirty && self.born.is_none() { return }
        let t = self.born.map_or(1., |b| (b.elapsed().as_secs_f32() * 1000. / ARRIVE).min(1.));
        if t >= 1. { self.born = None }
        let k = 1. - (1. - t).powi(3);
        let (fw, fh, pad) = (self.w + self.pad * 2, self.h + self.pad * 2, self.pad);
        if drawn || self.dirty {
            let out = unsafe { std::slice::from_raw_parts_mut(self.bits, (fw * fh) as usize) };
            for (o, s) in out.iter_mut().zip(&self.shade) { *o = (*s as u32) << 24 }
            for y in 0..self.h {
                let to = &mut out[((y + pad) * fw + pad) as usize..][..w];
                for (o, p) in to.iter_mut().zip(&self.px[(y * self.w) as usize..][..w]) {
                    // the shadow shows through the rounded corners
                    let under = (*o >> 24) * (255 - p.alpha as u32) / 255;
                    *o = (p.alpha as u32 + under) << 24 | (p.red as u32) << 16 | (p.green as u32) << 8 | p.blue as u32;
                }
            }
        }
        self.dirty = false;
        let at = POINT { x: self.x - pad, y: self.y - pad + ((1. - k) * 8. * self.scale) as i32 };
        let size = SIZE { cx: fw, cy: fh };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (k * 255.) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
        unsafe { UpdateLayeredWindow(self.hwnd, std::ptr::null_mut(), &at, &size, self.dc, &POINT { x: 0, y: 0 }, 0, &blend, ULW_ALPHA) };
    }

    fn spot(&self, x: i32, y: i32) -> LogicalPosition { LogicalPosition::new((x - self.pad) as f32 / self.scale, (y - self.pad) as f32 / self.scale) }
    pub fn pointer(&mut self, kind: PointerKind, x: i32, y: i32) {
        let position = self.spot(x, y);
        if !self.tracking {
            self.tracking = true;
            unsafe { TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 }) };
        }
        let button = PointerEventButton::Left;
        self.slint.dispatch_event(match kind { PointerKind::Move => WindowEvent::PointerMoved { position }, PointerKind::Down => WindowEvent::PointerPressed { position, button }, PointerKind::Up => WindowEvent::PointerReleased { position, button } });
        unsafe { match kind { PointerKind::Down => { SetCapture(self.hwnd); self.capture = true } PointerKind::Up if self.capture => { ReleaseCapture(); self.capture = false } _ => {} } }
    }
    /// One notch of a wheel is 120, and moves about two rows.
    pub fn wheel(&self, by: i32, x: i32, y: i32) { self.slint.dispatch_event(WindowEvent::PointerScrolled { position: self.spot(x, y), delta_x: 0., delta_y: by as f32 * 0.6 }) }
    pub fn left(&mut self) { self.tracking = false; if self.capture { return } self.slint.dispatch_event(WindowEvent::PointerExited) }
    pub fn key(&self, text: SharedString, down: bool) { self.slint.dispatch_event(if down { WindowEvent::KeyPressed { text } } else { WindowEvent::KeyReleased { text } }) }
    pub fn contains(&self, x: i32, y: i32) -> bool { x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h }
}
impl Drop for Surface { fn drop(&mut self) { unsafe { DestroyWindow(self.hwnd) }; self.free() } }

/// How dark each pixel of the shadow is: a rounded box, blurred three times.
fn shadow(w: i32, h: i32, pad: i32, radius: f32, scale: f32) -> Vec<u8> {
    let (fw, fh) = ((w + pad * 2) as usize, (h + pad * 2) as usize);
    let drop = 5. * scale;
    let inset = 2. * scale;
    let (cx, cy) = (fw as f32 / 2., fh as f32 / 2. + drop);
    let (hx, hy) = (w as f32 / 2. - radius - inset, h as f32 / 2. - radius - inset);
    let mut a: Vec<f32> = (0..fw * fh).map(|i| { let (x, y) = ((i % fw) as f32 + 0.5 - cx, (i / fw) as f32 + 0.5 - cy); let (dx, dy) = ((x.abs() - hx).max(0.), (y.abs() - hy).max(0.)); (radius - dx.hypot(dy) + 0.5).clamp(0., 1.) }).collect();
    let r = (5. * scale) as usize;
    let mut line = vec![0f32; fw.max(fh)];
    for _ in 0..3 {
        for (n, m, step, next) in [(fh, fw, 1, fw), (fw, fh, fw, 1)] {
            for j in 0..n {
                let at = |i: usize| j * next + i * step;
                let mut sum = (0..=r.min(m - 1)).map(|i| a[at(i)]).sum::<f32>();
                for i in 0..m { line[i] = sum / (2 * r + 1) as f32; if i + r + 1 < m { sum += a[at(i + r + 1)] } if i >= r { sum -= a[at(i - r)] } }
                for i in 0..m { a[at(i)] = line[i] }
            }
        }
    }
    a.into_iter().map(|v| (v * 0.42 * 255.) as u8).collect()
}

/// The window procedure for every surface.
pub unsafe extern "system" fn surface_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let id = hwnd as isize;
    let (x, y) = ((l & 0xffff) as i16 as i32, ((l >> 16) & 0xffff) as i16 as i32);
    let quiet = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } == 1;
    match msg {
        WM_MOUSEMOVE => tell(Event::Pointer(id, PointerKind::Move, x, y)),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => tell(Event::Pointer(id, PointerKind::Down, x, y)),
        WM_LBUTTONUP => tell(Event::Pointer(id, PointerKind::Up, x, y)),
        // the wheel gives a place on the screen, not in the window
        WM_MOUSEWHEEL => { let mut p = POINT { x, y }; unsafe { ScreenToClient(hwnd, &mut p) }; tell(Event::Wheel(id, (w >> 16) as i16 as i32, p.x, p.y)) }
        WM_MOUSELEAVE => tell(Event::Left(id)),
        WM_KEYDOWN => tell(Event::Key(id, w as u16, true, l & (1 << 30) != 0)),
        WM_KEYUP => tell(Event::Key(id, w as u16, false, false)),
        WM_ACTIVATE => tell(Event::Active(id, w & 0xffff != 0)),
        WM_MOUSEACTIVATE if quiet => return MA_NOACTIVATE as LRESULT,
        WM_DPICHANGED => tell(Event::Scale(id)),
        WM_SETCURSOR => { unsafe { SetCursor(LoadCursorW(std::ptr::null_mut(), IDC_ARROW)) }; return 1 }
        WM_CLOSE => tell(Event::Key(id, VK_ESCAPE, true, false)),
        _ => return unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
    0
}
