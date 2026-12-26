use crate::i18n::{self, Lang};
use crate::model::{hex_to_colorref, Accessory, Animal, Model, Pattern, Style};
use crate::overlay::wide;
use crate::pose::{Act, Animator, CANVAS_H, CANVAS_W, ORIGIN_U, build_rig, frac};
use crate::render::Renderer;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};
use windows::Win32::{
    Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM},
    Graphics::Gdi::{
        AlphaBlend, BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateDIBSection,
        CreateFontW, CreatePen, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, Ellipse, EndPaint,
        FillRect, GetDC, GetStockObject, GetTextExtentPoint32W, HBITMAP, HBRUSH, HDC, HFONT, HGDIOBJ,
        HPEN, InvalidateRect, LineTo, MoveToEx, PAINTSTRUCT, RDW_ALLCHILDREN, RDW_INVALIDATE,
        RDW_UPDATENOW, RedrawWindow, ReleaseDC, RoundRect, SelectObject, SetBkColor,
        SetBkMode, SetTextColor, UpdateWindow, AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO,
        BITMAPINFOHEADER, BLENDFUNCTION, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
        DEFAULT_PITCH, DIB_RGB_COLORS, DT_CENTER, DT_SINGLELINE, DT_VCENTER, FF_DONTCARE, FW_BOLD,
        FW_NORMAL, FW_SEMIBOLD, NULL_PEN, OUT_DEFAULT_PRECIS, PS_SOLID, SRCCOPY, TRANSPARENT,
    },
    UI::Controls::Dialogs::{ChooseColorW, GetOpenFileNameW, CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW, OFN_FILEMUSTEXIST, OPENFILENAMEW},
    UI::Controls::{DRAWITEMSTRUCT, ODS_SELECTED, SetScrollInfo},
    UI::Input::KeyboardAndMouse::{
        EnableWindow, IsWindowEnabled, ReleaseCapture, SetCapture, SetFocus, TrackMouseEvent,
        TME_LEAVE, TRACKMOUSEEVENT, VK_END, VK_HOME, VK_LEFT, VK_RIGHT,
    },
    UI::WindowsAndMessaging::*,
};
use windows::core::{PCWSTR, w};

const WM_MOUSELEAVE: u32 = 0x02A3;

const TBM_GETPOS: u32 = 0x0400;
const TBM_SETPOS: u32 = 0x0405;
const TBM_SETRANGE: u32 = 0x0406;

static STATE: OnceLock<Mutex<Option<Model>>> = OnceLock::new();
static DIRTY: AtomicBool = AtomicBool::new(false);
static FILLING: AtomicBool = AtomicBool::new(false);
static THUMBS_DIRTY: AtomicBool = AtomicBool::new(true);
static STUDIO: AtomicIsize = AtomicIsize::new(0);
static FORM: AtomicIsize = AtomicIsize::new(0);
static SHELF: AtomicIsize = AtomicIsize::new(0);
static TAB: AtomicIsize = AtomicIsize::new(0);
static SCALE: AtomicI32 = AtomicI32::new(100);
static FORM_SCROLL: AtomicI32 = AtomicI32::new(0);
static FORM_CONTENT: AtomicI32 = AtomicI32::new(0);
static SHELF_SCROLL: AtomicI32 = AtomicI32::new(0);
static SHELF_CONTENT: AtomicI32 = AtomicI32::new(0);
static SHELF_HOVER: AtomicI32 = AtomicI32::new(-1);
static SHELF_TRACK: AtomicBool = AtomicBool::new(false);
static PLAYING: AtomicI32 = AtomicI32::new(Act::Idle as i32);
static LANG: AtomicI32 = AtomicI32::new(0);

const ID_POWER: usize = 10;
const ID_STYLE_TAB: usize = 11;
const ID_CURSOR_TAB: usize = 12;
const ID_BONES: usize = 13;
const ID_COPY: usize = 14;
const ID_SURPRISE: usize = 15;
const ID_DELETE: usize = 16;
const ID_PICTURE: usize = 17;
const ID_PREVIEW: usize = 18;
const ID_DRAG: usize = 19;
const ID_ACT0: usize = 100;
const ID_NAME: usize = 300;
const ID_ANIMAL: usize = 301;
const ID_PATTERN: usize = 302;
const ID_FUR: usize = 303;
const ID_FUR2: usize = 304;
const ID_INNER: usize = 305;
const ID_EYE: usize = 306;
const ID_PUPIL: usize = 307;
const ID_EYE_SIZE: usize = 308;
const ID_PUPIL_SIZE: usize = 309;
const ID_NOSE: usize = 310;
const ID_CHUB: usize = 311;
const ID_HEAD: usize = 312;
const ID_EARS: usize = 313;
const ID_TAIL: usize = 314;
const ID_FLUFF: usize = 315;
const ID_WEAR: usize = 316;
const ID_WEAR_COLOR: usize = 317;
const ID_OUTLINE: usize = 318;
const ID_OUTLINE_W: usize = 319;
const ID_WORD: usize = 320;
const ID_ACCENT: usize = 321;
const ID_EMOJI: usize = 322;
const ID_SIZE: usize = 400;
const ID_OPACITY: usize = 401;
const ID_HIDE: usize = 402;
const ID_DOT: usize = 403;
const ID_TYPE: usize = 404;
const ID_NAPS: usize = 405;
const ID_SOUNDS: usize = 406;
const ID_VOLUME: usize = 407;
const ID_LOGIN: usize = 408;
const ID_RUN: usize = 409;
const ID_LANG: usize = 410;
const ID_FOLLOW_CARET: usize = 411;
const BONE_COLORS: [u32; 8] = [0x006B53E8, 0x00E0B34F, 0x006B53E8, 0x00E0B34F, 0x00E86B9A, 0x00E28A2B, 0x008CD062, 0x008CD062];
// Theme palette (Win32 COLORREF = 0x00BBGGRR)
const COL_BG: u32 = 0x00F8F5F2;
const COL_CARD: u32 = 0x00FFFFFF;
const COL_CARD_SOFT: u32 = 0x00F4EFEA;
const COL_BORDER: u32 = 0x00EAE1D9;
const COL_ACCENT: u32 = 0x00E28A2B;
const COL_ACCENT_SOFT: u32 = 0x00FCEFE2;
const COL_ACCENT_BORDER: u32 = 0x00E8A45A;
const COL_TEXT: u32 = 0x003B291E;
const COL_MUTED: u32 = 0x008B7464;
const COL_DISABLED: u32 = 0x00B8A394;
const COL_DANGER: u32 = 0x004444EF;
const COL_DANGER_SOFT: u32 = 0x00EDEDFE;
const COL_WHITE: u32 = 0x00FFFFFF;

struct Dib {
    bmp: HBITMAP,
    w: i32,
    h: i32,
}
impl Dib {
    fn from_bgra(w: i32, h: i32, data: &[u8]) -> Option<Self> {
        if w <= 0 || h <= 0 || data.len() < (w * h * 4) as usize { return None; }
        unsafe {
            let hdc = GetDC(None);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let res = CreateDIBSection(Some(hdc), &info, DIB_RGB_COLORS, &mut bits, None, 0);
            let _ = ReleaseDC(None, hdc);
            let bmp = res.ok()?;
            if !bits.is_null() {
                std::ptr::copy_nonoverlapping(data.as_ptr(), bits as *mut u8, (w * h * 4) as usize);
            }
            Some(Self { bmp, w, h })
        }
    }
}
impl Drop for Dib {
    fn drop(&mut self) {
        if !self.bmp.0.is_null() {
            unsafe { let _ = DeleteObject(HGDIOBJ(self.bmp.0)); }
        }
    }
}

struct GdiCache {
    scale: i32,
    br_bg: HBRUSH,
    br_card: HBRUSH,
    br_card_soft: HBRUSH,
    br_border: HBRUSH,
    br_accent: HBRUSH,
    br_accent_soft: HBRUSH,
    br_danger_soft: HBRUSH,
    br_danger_sel: HBRUSH,
    br_track_off: HBRUSH,
    pen_border: HPEN,
    pen_accent: HPEN,
    pen_accent_2: HPEN,
    pen_accent_border: HPEN,
    pen_danger: HPEN,
    pen_card_soft: HPEN,
    pen_track_off: HPEN,
    blit_dc: HDC,
}
impl GdiCache {
    fn new(scale: i32) -> Self {
        unsafe {
            let w2 = ((2.0 * scale as f32 / 100.0).round() as i32).max(1);
            Self {
                scale,
                br_bg: CreateSolidBrush(COLORREF(COL_BG)),
                br_card: CreateSolidBrush(COLORREF(COL_CARD)),
                br_card_soft: CreateSolidBrush(COLORREF(COL_CARD_SOFT)),
                br_border: CreateSolidBrush(COLORREF(COL_BORDER)),
                br_accent: CreateSolidBrush(COLORREF(COL_ACCENT)),
                br_accent_soft: CreateSolidBrush(COLORREF(COL_ACCENT_SOFT)),
                br_danger_soft: CreateSolidBrush(COLORREF(COL_DANGER_SOFT)),
                br_danger_sel: CreateSolidBrush(COLORREF(0x00DEDEFC)),
                br_track_off: CreateSolidBrush(COLORREF(0x00D6CEC6)),
                pen_border: CreatePen(PS_SOLID, 1, COLORREF(COL_BORDER)),
                pen_accent: CreatePen(PS_SOLID, 1, COLORREF(COL_ACCENT)),
                pen_accent_2: CreatePen(PS_SOLID, w2, COLORREF(COL_ACCENT)),
                pen_accent_border: CreatePen(PS_SOLID, 1, COLORREF(COL_ACCENT_BORDER)),
                pen_danger: CreatePen(PS_SOLID, 1, COLORREF(COL_DANGER)),
                pen_card_soft: CreatePen(PS_SOLID, 1, COLORREF(COL_CARD_SOFT)),
                pen_track_off: CreatePen(PS_SOLID, 1, COLORREF(0x00D6CEC6)),
                blit_dc: CreateCompatibleDC(None),
            }
        }
    }
}
impl Drop for GdiCache {
    fn drop(&mut self) {
        unsafe {
            for h in [
                HGDIOBJ(self.br_bg.0), HGDIOBJ(self.br_card.0), HGDIOBJ(self.br_card_soft.0),
                HGDIOBJ(self.br_border.0), HGDIOBJ(self.br_accent.0), HGDIOBJ(self.br_accent_soft.0),
                HGDIOBJ(self.br_danger_soft.0), HGDIOBJ(self.br_danger_sel.0), HGDIOBJ(self.br_track_off.0),
                HGDIOBJ(self.pen_border.0), HGDIOBJ(self.pen_accent.0), HGDIOBJ(self.pen_accent_2.0),
                HGDIOBJ(self.pen_accent_border.0), HGDIOBJ(self.pen_danger.0),
                HGDIOBJ(self.pen_card_soft.0), HGDIOBJ(self.pen_track_off.0),
            ] {
                if !h.0.is_null() { let _ = DeleteObject(h); }
            }
            if !self.blit_dc.0.is_null() { let _ = DeleteDC(self.blit_dc); }
        }
    }
}

struct Scratch { dc: HDC, bmp: HBITMAP, w: i32, h: i32 }
impl Drop for Scratch {
    fn drop(&mut self) {
        unsafe {
            if !self.bmp.0.is_null() { let _ = DeleteObject(HGDIOBJ(self.bmp.0)); }
            if !self.dc.0.is_null() { let _ = DeleteDC(self.dc); }
        }
    }
}

struct Preview {
    renderer: Renderer,
    anim: Animator,
    hwnd: HWND,
    drag: Option<i32>,
    bones: bool,
    lines: Vec<Vec<glam::Vec2>>,
}
struct Thumb { id: String, key: u64, dib: Option<Dib> }
struct Back { hwnd: isize, dc: HDC, bmp: HBITMAP, w: i32, h: i32 }
impl Drop for Back {
    fn drop(&mut self) {
        unsafe {
            if !self.bmp.0.is_null() { let _ = DeleteObject(HGDIOBJ(self.bmp.0)); }
            if !self.dc.0.is_null() { let _ = DeleteDC(self.dc); }
        }
    }
}

#[derive(Clone, Copy)]
struct SliderState {
    hwnd: isize,
    lo: i32,
    hi: i32,
    pos: i32,
    dragging: bool,
    changed: bool,
}

thread_local! {
    static PREVIEW: std::cell::RefCell<Option<Preview>> = const { std::cell::RefCell::new(None) };
    static THUMBS: std::cell::RefCell<Vec<Thumb>> = const { std::cell::RefCell::new(Vec::new()) };
    static SHELF_STYLES: std::cell::RefCell<Vec<Style>> = const { std::cell::RefCell::new(Vec::new()) };
    static FONT: std::cell::Cell<HFONT> = const { std::cell::Cell::new(HFONT(std::ptr::null_mut())) };
    static FONT_BOLD: std::cell::Cell<HFONT> = const { std::cell::Cell::new(HFONT(std::ptr::null_mut())) };
    static FONT_TITLE: std::cell::Cell<HFONT> = const { std::cell::Cell::new(HFONT(std::ptr::null_mut())) };
    static FONT_SMALL: std::cell::Cell<HFONT> = const { std::cell::Cell::new(HFONT(std::ptr::null_mut())) };
    static BRUSH_PAGE: std::cell::Cell<HBRUSH> = const { std::cell::Cell::new(HBRUSH(std::ptr::null_mut())) };
    static BRUSH_CARD: std::cell::Cell<HBRUSH> = const { std::cell::Cell::new(HBRUSH(std::ptr::null_mut())) };
    static GDI: std::cell::RefCell<Option<GdiCache>> = const { std::cell::RefCell::new(None) };
    static SCRATCH: std::cell::RefCell<Option<Scratch>> = const { std::cell::RefCell::new(None) };
    static STUDIO_ICON: std::cell::Cell<HICON> = const { std::cell::Cell::new(HICON(std::ptr::null_mut())) };
    static BADGE: std::cell::RefCell<Option<Dib>> = const { std::cell::RefCell::new(None) };
    static BADGE_KEY: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static FORM_KEY: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static SHELF_KEY: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static BUFS: std::cell::RefCell<Vec<Back>> = const { std::cell::RefCell::new(Vec::new()) };
    static SLIDERS: std::cell::RefCell<Vec<SliderState>> = const { std::cell::RefCell::new(Vec::new()) };
    static LAST_THUMB_REFRESH: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
}

fn with_gdi<R>(f: impl FnOnce(&GdiCache) -> R) -> R {
    let sc = SCALE.load(Ordering::Relaxed);
    GDI.with(|slot| {
        let mut g = slot.borrow_mut();
        if g.as_ref().is_none_or(|c| c.scale != sc) {
            *g = Some(GdiCache::new(sc));
        }
        f(g.as_ref().unwrap())
    })
}

unsafe fn scratch_paint(dst_hdc: HDC, rc: RECT, paint: impl FnOnce(HDC, RECT)) {
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    if w <= 0 || h <= 0 { return; }
    unsafe {
        SCRATCH.with(|slot| {
            let mut cell = slot.borrow_mut();
            let need = cell.as_ref().is_none_or(|s| s.w < w || s.h < h);
            if need {
                let nw = cell.as_ref().map_or(w, |s| s.w.max(w));
                let nh = cell.as_ref().map_or(h, |s| s.h.max(h));
                let dc = CreateCompatibleDC(Some(dst_hdc));
                let bmp = CreateCompatibleBitmap(dst_hdc, nw, nh);
                *cell = Some(Scratch { dc, bmp, w: nw, h: nh });
            }
            let s = cell.as_ref().unwrap();
            let old = SelectObject(s.dc, HGDIOBJ(s.bmp.0));
            paint(s.dc, RECT { left: 0, top: 0, right: w, bottom: h });
            let _ = BitBlt(dst_hdc, rc.left, rc.top, w, h, Some(s.dc), 0, 0, SRCCOPY);
            SelectObject(s.dc, old);
        });
    }
}

fn state() -> &'static Mutex<Option<Model>> { STATE.get_or_init(|| Mutex::new(None)) }
fn scale() -> f32 { SCALE.load(Ordering::Relaxed) as f32 / 100.0 }
fn px(v: i32) -> i32 { (v as f32 * scale()).round() as i32 }
fn hwnd_of(slot: &AtomicIsize) -> HWND { HWND(slot.load(Ordering::Relaxed) as *mut _) }
fn touch() { DIRTY.store(true, Ordering::Relaxed); }
fn snapshot() -> Option<Model> { state().lock().unwrap().clone() }
fn lang() -> Lang { Lang::ALL.get(LANG.load(Ordering::Relaxed) as usize).copied().unwrap_or(Lang::En) }
fn t() -> &'static i18n::Tr { i18n::tr(lang()) }

fn dlg(hwnd: HWND, id: usize) -> HWND {
    unsafe {
        let direct = GetDlgItem(Some(hwnd), id as i32).unwrap_or_default();
        if !direct.0.is_null() { return direct; }
        let form = hwnd_of(&FORM);
        if !form.0.is_null() {
            return GetDlgItem(Some(form), id as i32).unwrap_or_default();
        }
        HWND::default()
    }
}

#[allow(clippy::too_many_arguments)]
fn create(parent: HWND, cls: &str, text: &str, style: WINDOW_STYLE, x: i32, y: i32, w: i32, h: i32, id: usize) -> HWND {
    unsafe {
        let c = wide(cls);
        let t = wide(text);
        let st = WINDOW_STYLE(style.0 | WS_CLIPSIBLINGS.0);
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), PCWSTR(c.as_ptr()), PCWSTR(t.as_ptr()), st, x, y, w, h, Some(parent), Some(HMENU(id as *mut _)), Some(windows::Win32::Foundation::HINSTANCE(crate::platform::module().0)), None).unwrap_or_default();
        let font = FONT.with(|f| f.get());
        if !font.0.is_null() { let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1))); }
        hwnd
    }
}

pub fn slider_value_from_x(x: i32, left: i32, right: i32, lo: i32, hi: i32) -> i32 {
    if hi <= lo { return lo; }
    let span = right - left;
    if span <= 0 { return lo; }
    let t = ((x - left) as f64 / span as f64).clamp(0.0, 1.0);
    (lo as f64 + t * (hi - lo) as f64).round() as i32
}

fn slider_track_bounds(rc: RECT) -> (i32, i32, i32, i32) {
    let rad = px(6).max(5);
    let left = rc.left + rad + px(1);
    let right = (rc.right - rad - px(1)).max(left);
    let mid = (rc.top + rc.bottom) / 2;
    (left, right, mid, rad)
}

fn slider_get(hwnd: HWND) -> SliderState {
    let key = hwnd.0 as isize;
    SLIDERS.with(|s| {
        s.borrow()
            .iter()
            .copied()
            .find(|st| st.hwnd == key)
            .unwrap_or(SliderState { hwnd: key, lo: 0, hi: 100, pos: 0, dragging: false, changed: false })
    })
}

fn slider_update(hwnd: HWND, f: impl FnOnce(&mut SliderState)) -> SliderState {
    let key = hwnd.0 as isize;
    SLIDERS.with(|s| {
        let mut list = s.borrow_mut();
        if let Some(st) = list.iter_mut().find(|st| st.hwnd == key) {
            f(st);
            *st
        } else {
            let mut st = SliderState { hwnd: key, lo: 0, hi: 100, pos: 0, dragging: false, changed: false };
            f(&mut st);
            list.push(st);
            st
        }
    })
}

unsafe fn notify_slider(hwnd: HWND, code: u32) {
    unsafe {
        if !is_open() { return; }
        let parent = GetParent(hwnd).unwrap_or_default();
        if !parent.0.is_null() && IsWindow(Some(parent)).as_bool() {
            let _ = SendMessageW(parent, WM_HSCROLL, Some(WPARAM(code as usize)), Some(LPARAM(hwnd.0 as isize)));
        }
    }
}

fn slider(parent: HWND, id: usize, x: i32, y: i32, w: i32) -> HWND {
    create(parent, "PawCursorSlider", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0), x, y, w, px(22), id)
}

fn set_slider(hwnd: HWND, id: usize, lo: i32, hi: i32, value: i32) {
    unsafe {
        let h = dlg(hwnd, id);
        let _ = SendMessageW(h, TBM_SETRANGE, Some(WPARAM(1)), Some(LPARAM(((hi as isize) << 16) | (lo as isize & 0xffff))));
        let _ = SendMessageW(h, TBM_SETPOS, Some(WPARAM(1)), Some(LPARAM(value as isize)));
    }
}

fn slider_pos(hwnd: HWND, id: usize) -> i32 {
    unsafe { SendMessageW(dlg(hwnd, id), TBM_GETPOS, None, None).0 as i32 }
}

fn text_of(hwnd: HWND, id: usize) -> String {
    unsafe {
        let mut buf = [0u16; 64];
        let n = GetWindowTextW(dlg(hwnd, id), &mut buf);
        if n > 0 { String::from_utf16_lossy(&buf[..n as usize]) } else { String::new() }
    }
}

fn checked(hwnd: HWND, id: usize) -> bool {
    unsafe { SendMessageW(dlg(hwnd, id), BM_GETCHECK, None, None).0 != 0 }
}

fn combo(hwnd: HWND, id: usize) -> i32 {
    unsafe { SendMessageW(dlg(hwnd, id), CB_GETCURSEL, None, None).0 as i32 }
}

fn set_text(hwnd: HWND, id: usize, text: &str) {
    unsafe { let _ = SetWindowTextW(dlg(hwnd, id), PCWSTR(wide(text).as_ptr())); }
}

pub fn is_open() -> bool {
    let raw = STUDIO.load(Ordering::Relaxed);
    raw != 0 && unsafe { IsWindow(Some(HWND(raw as *mut _))).as_bool() }
}

pub fn hwnd() -> HWND { hwnd_of(&STUDIO) }

pub fn poll() -> Option<Model> {
    if DIRTY.swap(false, Ordering::Relaxed) { snapshot() } else { None }
}

fn edit(f: impl FnOnce(&mut Model)) {
    if FILLING.load(Ordering::Relaxed) { return; }
    if let Some(m) = state().lock().unwrap().as_mut() {
        f(m);
        touch();
    }
}

fn pick_color(hwnd: HWND, current: &str) -> Option<String> {
    let rgb = u32::from_str_radix(current, 16).unwrap_or(0);
    let color = COLORREF(((rgb & 0xff) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 0xff));
    let mut custom = [COLORREF(0); 16];
    let mut cc = CHOOSECOLORW {
        lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
        hwndOwner: hwnd,
        rgbResult: color,
        lpCustColors: custom.as_mut_ptr(),
        Flags: CC_FULLOPEN | CC_RGBINIT,
        ..Default::default()
    };
    if unsafe { ChooseColorW(&mut cc) }.as_bool() {
        let v = cc.rgbResult.0;
        Some(format!("{:02X}{:02X}{:02X}", v & 0xff, (v >> 8) & 0xff, (v >> 16) & 0xff))
    } else {
        None
    }
}

fn clear_children(parent: HWND, lo: i32, hi: i32) {
    unsafe {
        let mut child = GetWindow(parent, GW_CHILD).unwrap_or_default();
        let mut ids = Vec::new();
        while !child.0.is_null() {
            let id = GetDlgCtrlID(child);
            if (lo..hi).contains(&id) { ids.push(child); }
            child = GetWindow(child, GW_HWNDNEXT).unwrap_or_default();
        }
        for h in ids { let _ = DestroyWindow(h); }
    }
}

fn fy(y: i32) -> i32 { y - FORM_SCROLL.load(Ordering::Relaxed) }

fn drop_buf(hwnd: HWND) {
    BUFS.with(|slot| {
        let mut bufs = slot.borrow_mut();
        if let Some(i) = bufs.iter().position(|b| b.hwnd == hwnd.0 as isize) {
            bufs.swap_remove(i);
        }
    });
}

unsafe fn paint_to(hwnd: HWND, hdc: HDC, paint: impl FnOnce(HDC, RECT)) {
    unsafe {
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        if rc.right <= 0 || rc.bottom <= 0 { return; }
        BUFS.with(|slot| {
            let mut bufs = slot.borrow_mut();
            let i = if let Some(i) = bufs.iter().position(|b| b.hwnd == hwnd.0 as isize) {
                if bufs[i].w != rc.right || bufs[i].h != rc.bottom {
                    bufs.swap_remove(i);
                    bufs.push(Back {
                        hwnd: hwnd.0 as isize,
                        dc: CreateCompatibleDC(Some(hdc)),
                        bmp: CreateCompatibleBitmap(hdc, rc.right, rc.bottom),
                        w: rc.right,
                        h: rc.bottom,
                    });
                    bufs.len() - 1
                } else { i }
            } else {
                bufs.push(Back {
                    hwnd: hwnd.0 as isize,
                    dc: CreateCompatibleDC(Some(hdc)),
                    bmp: CreateCompatibleBitmap(hdc, rc.right, rc.bottom),
                    w: rc.right,
                    h: rc.bottom,
                });
                bufs.len() - 1
            };
            let mem = bufs[i].dc;
            let old = SelectObject(mem, HGDIOBJ(bufs[i].bmp.0));
            paint(mem, rc);
            let _ = BitBlt(hdc, 0, 0, rc.right, rc.bottom, Some(mem), 0, 0, SRCCOPY);
            SelectObject(mem, old);
        });
    }
}

unsafe fn buffered(hwnd: HWND, paint: impl FnOnce(HDC, RECT)) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        paint_to(hwnd, hdc, paint);
        let _ = EndPaint(hwnd, &ps);
    }
}

unsafe fn pill_cached(hdc: HDC, rc: RECT, brush: HBRUSH, pen: HPEN, radius: i32) {
    unsafe {
        let old_b = SelectObject(hdc, HGDIOBJ(brush.0));
        let old_p = SelectObject(hdc, HGDIOBJ(pen.0));
        let _ = RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, radius, radius);
        SelectObject(hdc, old_b);
        SelectObject(hdc, old_p);
    }
}

unsafe fn paint_preview(hdc: HDC, rc: RECT) {
    unsafe {
        with_gdi(|g| {
            let _ = FillRect(hdc, &rc, g.br_bg);
            pill_cached(hdc, rc, g.br_card, g.pen_border, px(20));
            let old_b = SelectObject(hdc, HGDIOBJ(g.br_card_soft.0));
            let old_p = SelectObject(hdc, GetStockObject(NULL_PEN));
            let cx = rc.right / 2;
            let _ = Ellipse(hdc, cx - px(160), px(178), cx + px(160), px(294));
            SelectObject(hdc, old_b);
            SelectObject(hdc, old_p);
        });
        PREVIEW.with(|p| {
            if let Some(p) = p.borrow().as_ref() {
                let (w, h) = p.renderer.pixel_size();
                let left = (rc.right - w) / 2;
                let top = -px(48);
                let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, BlendFlags: 0 };
                let _ = AlphaBlend(hdc, left, top, w, h, p.renderer.hdc(), 0, 0, w, h, blend);
                if p.bones {
                    let scale = w as f32 / CANVAS_W;
                    for (i, line) in p.lines.iter().enumerate() {
                        let pen = CreatePen(PS_SOLID, px(2).max(1), COLORREF(BONE_COLORS[i % 8]));
                        let old = SelectObject(hdc, HGDIOBJ(pen.0));
                        for pair in line.windows(2) {
                            let x0 = left + (pair[0].x * scale) as i32;
                            let y0 = top + h - (pair[0].y * scale) as i32;
                            let x1 = left + (pair[1].x * scale) as i32;
                            let y1 = top + h - (pair[1].y * scale) as i32;
                            let _ = MoveToEx(hdc, x0, y0, None);
                            let _ = LineTo(hdc, x1, y1);
                        }
                        SelectObject(hdc, old);
                        let _ = DeleteObject(HGDIOBJ(pen.0));
                    }
                }
            }
        });
    }
}

fn fill(hdc: HDC, rc: RECT, color: u32) {
    unsafe {
        let brush = CreateSolidBrush(COLORREF(color));
        let _ = FillRect(hdc, &rc, brush);
        let _ = DeleteObject(HGDIOBJ(brush.0));
    }
}

fn pill_bordered(hdc: HDC, rc: RECT, color: u32, border: u32, radius: i32) {
    unsafe {
        let brush = CreateSolidBrush(COLORREF(color));
        let pen = CreatePen(PS_SOLID, 1, COLORREF(border));
        let old_b = SelectObject(hdc, HGDIOBJ(brush.0));
        let old_p = SelectObject(hdc, HGDIOBJ(pen.0));
        let _ = RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, radius, radius);
        SelectObject(hdc, old_b);
        SelectObject(hdc, old_p);
        let _ = DeleteObject(HGDIOBJ(brush.0));
        let _ = DeleteObject(HGDIOBJ(pen.0));
    }
}

fn text_w(text: &str) -> i32 {
    unsafe {
        let hdc = GetDC(None);
        let font = FONT.with(|f| f.get());
        let old = SelectObject(hdc, HGDIOBJ(font.0));
        let buf = wide(text);
        let mut sz = SIZE::default();
        let _ = GetTextExtentPoint32W(hdc, &buf[..buf.len().saturating_sub(1)], &mut sz);
        SelectObject(hdc, old);
        let _ = ReleaseDC(None, hdc);
        sz.cx + px(26)
    }
}

fn label(parent: HWND, text: &str, x: i32, y: i32, w: i32, n: &mut usize) {
    create(parent, "STATIC", text, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0), x, fy(y), w, px(22), 500 + *n);
    *n += 1;
}

fn head(parent: HWND, text: &str, x: i32, y: i32, n: &mut usize) {
    let h = create(parent, "STATIC", text, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0), x, fy(y), px(240), px(22), 500 + *n);
    unsafe { let _ = SendMessageW(h, WM_SETFONT, Some(WPARAM(FONT_BOLD.with(|f| f.get()).0 as usize)), Some(LPARAM(1))); }
    *n += 1;
}

fn note(parent: HWND, text: &str, x: i32, y: i32, h: i32, n: &mut usize) {
    let w = create(parent, "STATIC", text, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0), x, fy(y), px(268), h, 700 + *n);
    unsafe { let _ = SendMessageW(w, WM_SETFONT, Some(WPARAM(FONT_SMALL.with(|f| f.get()).0 as usize)), Some(LPARAM(1))); }
    *n += 1;
}

fn fill_combo(hwnd: HWND, id: usize, labels: &[&str], sel: i32) {
    unsafe {
        let h = dlg(hwnd, id);
        let _ = SendMessageW(h, CB_RESETCONTENT, None, None);
        for label in labels {
            let t = wide(label);
            let _ = SendMessageW(h, CB_ADDSTRING, None, Some(LPARAM(t.as_ptr() as isize)));
        }
        let _ = SendMessageW(h, CB_SETCURSEL, Some(WPARAM(sel.max(0) as usize)), None);
    }
}

fn fnv(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x1000_0000_01B3);
    }
    h
}

fn form_need(m: &Model) -> u64 {
    let tab = TAB.load(Ordering::Relaxed) as u64;
    let l = lang().index() as u64;
    if tab == 1 {
        1 | (l << 8)
    } else {
        let s = m.current();
        2 | (l << 8)
            | ((s.is_builtin() as u64) << 16)
            | ((s.animal.index() as u64) << 18)
            | (((s.pattern == Pattern::Solid) as u64) << 24)
            | (((s.accessory == Accessory::None) as u64) << 25)
            | (((s.animal == Animal::Picture) as u64) << 26)
    }
}

fn build_style_form(form: HWND, s: &Style) -> i32 {
    let tr = t();
    let x = px(14);
    let mut y = px(10);
    let mut n = 0usize;
    let row = |form: HWND, text: &str, y: i32, n: &mut usize| { label(form, text, x, y, px(92), n); };
    row(form, tr.name, y, &mut n);
    create(form, "EDIT", &s.name, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_BORDER.0 | ES_AUTOHSCROLL as u32), x + px(92), fy(y), px(168), px(24), ID_NAME);
    y += px(32);
    if s.is_builtin() {
        note(form, tr.builtin_note, x, y, px(20), &mut n);
        y += px(24);
    }
    row(form, tr.character, y, &mut n);
    create(form, "COMBOBOX", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0), x + px(92), fy(y), px(168), px(180), ID_ANIMAL);
    y += px(32);
    if s.animal == Animal::Picture {
        row(form, tr.emoji, y, &mut n);
        create(form, "EDIT", &s.emoji, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_BORDER.0), x + px(92), fy(y), px(168), px(24), ID_EMOJI);
        y += px(28);
        note(form, tr.emoji_note, x, y, px(36), &mut n);
        y += px(40);
        create(form, "BUTTON", tr.picture, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0), x, fy(y), px(180), px(28), ID_PICTURE);
        y += px(36);
    } else {
        head(form, tr.coat, x, y, &mut n); y += px(26);
        row(form, tr.pattern, y, &mut n);
        create(form, "COMBOBOX", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0), x + px(92), fy(y), px(168), px(180), ID_PATTERN);
        y += px(32);
        for (id, text) in [(ID_FUR, tr.main_colour), (ID_FUR2, tr.second_colour), (ID_INNER, tr.inner)] {
            if id == ID_FUR2 && s.pattern == Pattern::Solid && s.animal != Animal::Bear { continue; }
            row(form, text, y, &mut n);
            create(form, "BUTTON", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_OWNERDRAW as u32), x + px(214), fy(y), px(46), px(22), id);
            y += px(30);
        }
        head(form, tr.face, x, y, &mut n); y += px(26);
        row(form, tr.eyes, y, &mut n); create(form, "BUTTON", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_OWNERDRAW as u32), x + px(214), fy(y), px(46), px(22), ID_EYE); y += px(30);
        row(form, tr.pupils, y, &mut n); create(form, "BUTTON", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_OWNERDRAW as u32), x + px(214), fy(y), px(46), px(22), ID_PUPIL); y += px(30);
        row(form, tr.eye_size, y, &mut n); slider(form, ID_EYE_SIZE, x + px(92), fy(y), px(168)); y += px(30);
        row(form, tr.pupil_size, y, &mut n); slider(form, ID_PUPIL_SIZE, x + px(92), fy(y), px(168)); y += px(30);
        if matches!(s.animal, Animal::Cat | Animal::Bunny | Animal::Bear) {
            create(form, "BUTTON", tr.nose, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_AUTOCHECKBOX as u32), x, fy(y), px(120), px(22), ID_NOSE);
            y += px(28);
        }
        head(form, tr.shape, x, y, &mut n); y += px(26);
        for (id, text) in [(ID_CHUB, tr.body), (ID_HEAD, tr.head), (ID_EARS, tr.ears), (ID_TAIL, tr.tail)] {
            row(form, text, y, &mut n); slider(form, id, x + px(92), fy(y), px(168)); y += px(30);
        }
        if s.animal != Animal::Bunny && s.animal != Animal::Bear {
            row(form, tr.fluff, y, &mut n); slider(form, ID_FLUFF, x + px(92), fy(y), px(168)); y += px(30);
        }
        head(form, tr.extras, x, y, &mut n); y += px(26);
        row(form, tr.wearing, y, &mut n);
        create(form, "COMBOBOX", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | CBS_DROPDOWNLIST as u32), x + px(92), fy(y), px(168), px(140), ID_WEAR);
        y += px(32);
        if s.accessory != Accessory::None {
            row(form, tr.wear_colour, y, &mut n);
            create(form, "BUTTON", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_OWNERDRAW as u32), x + px(214), fy(y), px(46), px(22), ID_WEAR_COLOR);
            y += px(30);
        }
    }
    head(form, tr.sticker, x, y, &mut n); y += px(26);
    row(form, tr.edge_colour, y, &mut n); create(form, "BUTTON", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_OWNERDRAW as u32), x + px(214), fy(y), px(46), px(22), ID_OUTLINE); y += px(30);
    row(form, tr.edge_width, y, &mut n); slider(form, ID_OUTLINE_W, x + px(92), fy(y), px(168)); y += px(30);
    row(form, tr.says, y, &mut n); create(form, "EDIT", &s.word, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_BORDER.0), x + px(92), fy(y), px(168), px(24), ID_WORD); y += px(32);
    row(form, tr.accent, y, &mut n); create(form, "BUTTON", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_OWNERDRAW as u32), x + px(214), fy(y), px(46), px(22), ID_ACCENT);
    y + px(36)
}

fn build_cursor_form(form: HWND, m: &Model) -> i32 {
    let tr = t();
    let x = px(14);
    let mut y = px(10);
    let mut n = 0usize;
    label(form, tr.size, x, y, px(80), &mut n); slider(form, ID_SIZE, x + px(80), fy(y), px(180)); y += px(30);
    label(form, tr.opacity, x, y, px(80), &mut n); slider(form, ID_OPACITY, x + px(80), fy(y), px(180)); y += px(30);
    label(form, tr.run_speed, x, y, px(80), &mut n); slider(form, ID_RUN, x + px(80), fy(y), px(180)); y += px(34);
    for (id, text, on) in [
        (ID_HIDE, tr.hide, m.settings.hide_pointer),
        (ID_DOT, tr.dot, m.settings.show_dot),
        (ID_TYPE, tr.typing, m.settings.hide_typing),
        (ID_FOLLOW_CARET, tr.follow_caret, m.settings.follow_caret),
        (ID_NAPS, tr.naps, m.settings.naps),
        (ID_SOUNDS, tr.sounds, m.settings.sounds),
    ] {
        create(form, "BUTTON", text, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_AUTOCHECKBOX as u32), x, fy(y), px(260), px(22), id);
        unsafe { let _ = SendMessageW(dlg(hwnd_of(&STUDIO), id), BM_SETCHECK, Some(WPARAM(on as usize)), None); }
        y += px(24);
    }
    label(form, tr.volume, x, y, px(80), &mut n); slider(form, ID_VOLUME, x + px(80), fy(y), px(180)); y += px(30);
    create(form, "BUTTON", tr.login, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_AUTOCHECKBOX as u32), x, fy(y), px(220), px(22), ID_LOGIN);
    unsafe { let _ = SendMessageW(dlg(hwnd_of(&STUDIO), ID_LOGIN), BM_SETCHECK, Some(WPARAM(crate::platform::autostart_on() as usize)), None); }
    y += px(28);
    head(form, tr.reacts, x, y, &mut n); y += px(22);
    note(form, tr.react_note, x, y, px(136), &mut n); y += px(140);
    note(form, tr.hotkey, x, y, px(36), &mut n);
    y + px(42)
}

fn sync_form(hwnd: HWND) {
    let Some(m) = snapshot() else { return };
    let s = m.current();
    FILLING.store(true, Ordering::Relaxed);
    unsafe {
        let _ = InvalidateRect(Some(dlg(hwnd, ID_POWER)), None, false);
        let _ = EnableWindow(dlg(hwnd, ID_BONES), s.animal != Animal::Picture);
        let _ = EnableWindow(dlg(hwnd, ID_DELETE), !s.is_builtin());
    }
    if TAB.load(Ordering::Relaxed) == 0 {
        unsafe {
            let _ = SetWindowTextW(dlg(hwnd, ID_NAME), PCWSTR(wide(&s.name).as_ptr()));
            if s.animal == Animal::Picture {
                let _ = SetWindowTextW(dlg(hwnd, ID_EMOJI), PCWSTR(wide(&s.emoji).as_ptr()));
            }
            let _ = SetWindowTextW(dlg(hwnd, ID_WORD), PCWSTR(wide(&s.word).as_ptr()));
            let _ = SendMessageW(dlg(hwnd, ID_NOSE), BM_SETCHECK, Some(WPARAM(s.nose as usize)), None);
        }
        let animals = Animal::ALL.map(|a| i18n::animal(lang(), a));
        fill_combo(hwnd, ID_ANIMAL, &animals, s.animal.index() as i32);
        if s.animal != Animal::Picture {
            let labels: Vec<&str> = Pattern::ALL.iter().map(|p| i18n::pattern(lang(), *p)).collect();
            fill_combo(hwnd, ID_PATTERN, &labels, s.pattern as i32);
            let wear: Vec<&str> = Accessory::ALL.iter().map(|a| i18n::accessory(lang(), *a)).collect();
            fill_combo(hwnd, ID_WEAR, &wear, s.accessory as i32);
            set_slider(hwnd, ID_EYE_SIZE, 60, 140, (s.eye_size * 100.0) as i32);
            set_slider(hwnd, ID_PUPIL_SIZE, 30, 95, (s.pupil_size * 100.0) as i32);
            set_slider(hwnd, ID_CHUB, 80, 135, (s.chub * 100.0) as i32);
            set_slider(hwnd, ID_HEAD, 80, 125, (s.head * 100.0) as i32);
            set_slider(hwnd, ID_EARS, 50, 150, (s.ears * 100.0) as i32);
            set_slider(hwnd, ID_TAIL, 40, 130, (s.tail * 100.0) as i32);
            set_slider(hwnd, ID_FLUFF, 80, 300, (s.fluff * 100.0) as i32);
        }
        set_slider(hwnd, ID_OUTLINE_W, 0, 200, (s.outline_width * 100.0) as i32);
    } else {
        set_slider(hwnd, ID_SIZE, 36, 150, m.settings.size as i32);
        set_slider(hwnd, ID_OPACITY, 30, 100, (m.settings.opacity * 100.0) as i32);
        set_slider(hwnd, ID_RUN, 50, 180, (m.settings.run_speed * 100.0) as i32);
        set_slider(hwnd, ID_VOLUME, 5, 100, (m.settings.sound_volume * 100.0) as i32);
        unsafe {
            let _ = EnableWindow(dlg(hwnd, ID_DOT), m.settings.hide_pointer);
            let _ = EnableWindow(dlg(hwnd, ID_VOLUME), m.settings.sounds);
            let _ = SendMessageW(dlg(hwnd, ID_TYPE), BM_SETCHECK, Some(WPARAM(m.settings.hide_typing as usize)), None);
            let _ = SendMessageW(dlg(hwnd, ID_FOLLOW_CARET), BM_SETCHECK, Some(WPARAM(m.settings.follow_caret as usize)), None);
            let _ = SendMessageW(dlg(hwnd, ID_LOGIN), BM_SETCHECK, Some(WPARAM(crate::platform::autostart_on() as usize)), None);
        }
    }
    let names: Vec<&str> = Lang::ALL.iter().map(|l| l.native()).collect();
    fill_combo(hwnd, ID_LANG, &names, lang().index());
    FILLING.store(false, Ordering::Relaxed);
}

pub fn sync_autostart() {
    if !is_open() || TAB.load(Ordering::Relaxed) != 1 { return; }
    let cb = dlg(hwnd_of(&STUDIO), ID_LOGIN);
    if !cb.0.is_null() {
        FILLING.store(true, Ordering::Relaxed);
        unsafe { let _ = SendMessageW(cb, BM_SETCHECK, Some(WPARAM(crate::platform::autostart_on() as usize)), None); }
        FILLING.store(false, Ordering::Relaxed);
    }
}

fn style_key(s: &Style) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for part in [&s.id, &s.name, &s.fur, &s.fur2, &s.eye, &s.pupil, &s.inner, &s.outline, &s.accessory_color, &s.emoji] {
        h = fnv(h, part.as_bytes());
        h = fnv(h, &[0xff]);
    }
    h = fnv(h, s.image_file.as_deref().unwrap_or("").as_bytes());
    h = fnv(h, &[0xff]);
    let meta = [s.animal.index() as u8, s.pattern as u8, s.accessory as u8, s.nose as u8];
    h = fnv(h, &meta);
    for v in [s.chub, s.head, s.ears, s.tail, s.fluff, s.eye_size, s.pupil_size, s.outline_width] {
        h = fnv(h, &((v * 100.0).round() as i32).to_le_bytes());
    }
    h.max(1)
}

fn render_thumb_with(renderer: &mut Renderer, style: &Style) -> Option<Dib> {
    let side = px(72).max(48);
    let mut out = vec![0u8; (side * side * 4) as usize];
    let mut anim = Animator::default();
    anim.heading = -2.2;
    anim.play(Act::Sit, true);
    anim.snap();
    let scale = side as f32 / 168.0;
    let w = (CANVAS_W * scale).ceil() as u32;
    let h = (CANVAS_H * scale).ceil() as u32;
    let drawn = if style.animal == Animal::Picture {
        renderer.draw_sticker(style, anim.pose, -1.5, w, h, scale)
    } else {
        let rig = build_rig(anim.pose, style, anim.heading, anim.eyes(), -1.0, 0.0, 0.0);
        renderer.draw(&rig.prims, &rig.u, w, h, scale)
    };
    if !drawn {
        return None;
    }
    let src = renderer.pixels();
    let (rw, rh) = renderer.pixel_size();
    let rw = rw.max(0) as usize;
    let rh = rh.max(0) as usize;
    let s = side as usize;
    let sx = rw.saturating_sub(s) / 2;
    let sy = rh.saturating_sub(s) / 2;
    let dx = s.saturating_sub(rw) / 2;
    let dy = s.saturating_sub(rh) / 2;
    let copy_w = rw.saturating_sub(sx).min(s.saturating_sub(dx));
    let copy_h = rh.saturating_sub(sy).min(s.saturating_sub(dy));
    if src.len() >= rw * rh * 4 {
        for row in 0..copy_h {
            let si = ((row + sy) * rw + sx) * 4;
            let di = ((row + dy) * s + dx) * 4;
            out[di..di + copy_w * 4].copy_from_slice(&src[si..si + copy_w * 4]);
        }
    }
    Dib::from_bgra(side, side, &out)
}

fn render_badge_with(renderer: &mut Renderer, style: &Style) {
    let side = px(32).max(24);
    let mut out = vec![0u8; (side * side * 4) as usize];
    let mut anim = Animator::default();
    anim.heading = -1.75;
    anim.play(Act::Sit, true);
    anim.snap();
    let (face, top_u) = match style.animal {
        Animal::Picture => (116.0, ORIGIN_U.y + 46.0 + 58.0),
        Animal::Bunny => (106.0, 92.0 + 106.0),
        _ => (78.0, 92.0 + 78.0),
    };
    let scale = side as f32 / face;
    let w = (CANVAS_W * scale).ceil() as u32;
    let h = (CANVAS_H * scale).ceil() as u32;
    let drawn = if style.animal == Animal::Picture {
        renderer.draw_sticker(style, anim.pose, -1.5, w, h, scale)
    } else {
        let rig = build_rig(anim.pose, style, anim.heading, anim.eyes(), -1.0, 0.0, 0.0);
        renderer.draw(&rig.prims, &rig.u, w, h, scale)
    };
    if !drawn {
        return;
    }
    unsafe {
        let hdc = GetDC(None);
        let mem = CreateCompatibleDC(Some(hdc));
        let bmp = CreateCompatibleBitmap(hdc, side, side);
        let old = SelectObject(mem, HGDIOBJ(bmp.0));
        let rc = RECT { left: 0, top: 0, right: side, bottom: side };
        fill(mem, rc, COL_BG);
        pill_bordered(mem, rc, COL_CARD, COL_BORDER, side);
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, BlendFlags: 0 };
        let sx = ((ORIGIN_U.x - face / 2.0) * scale) as i32;
        let sy = h as i32 - (top_u * scale) as i32;
        let _ = AlphaBlend(mem, 0, 0, side, side, renderer.hdc(), sx.max(0), sy.max(0), side, side, blend);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: side,
                biHeight: -side,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let _ = windows::Win32::Graphics::Gdi::GetDIBits(mem, bmp, 0, side as u32, Some(out.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
        SelectObject(mem, old);
        let _ = DeleteObject(HGDIOBJ(bmp.0));
        let _ = DeleteDC(mem);
        let _ = ReleaseDC(None, hdc);
    }
    let dib = Dib::from_bgra(side, side, &out);
    BADGE.with(|b| *b.borrow_mut() = dib);
}

fn refresh_thumb(hwnd: HWND) {
    let Some(m) = snapshot() else { return };
    let style = m.current();
    let key = style_key(style);
    if BADGE_KEY.with(|k| k.get() != key) {
        BADGE_KEY.with(|k| k.set(0));
        THUMBS_DIRTY.store(true, Ordering::Relaxed);
    }
    THUMBS.with(|cache| {
        let mut c = cache.borrow_mut();
        let before = c.len();
        c.retain(|t| t.id != style.id || t.key == key);
        if c.len() != before || !c.iter().any(|t| t.id == style.id) {
            THUMBS_DIRTY.store(true, Ordering::Relaxed);
        }
    });
    let shelf = hwnd_of(&SHELF);
    if !shelf.0.is_null() {
        unsafe { let _ = InvalidateRect(Some(shelf), None, false); }
    }
    unsafe {
        let rc = RECT { left: px(20), top: px(12), right: px(56), bottom: px(48) };
        let _ = InvalidateRect(Some(hwnd), Some(&rc), false);
    }
}

unsafe extern "system" fn slider_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_ERASEBKGND => LRESULT(1),
            WM_ENABLE => {
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            TBM_SETRANGE => {
                let lo = (lp.0 as usize & 0xffff) as u16 as i16 as i32;
                let hi = (((lp.0 as usize) >> 16) & 0xffff) as u16 as i16 as i32;
                let hi = hi.max(lo);
                slider_update(hwnd, |st| {
                    st.lo = lo;
                    st.hi = hi;
                    st.pos = st.pos.clamp(lo, hi);
                });
                if wp.0 != 0 {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            TBM_SETPOS => {
                let val = lp.0 as i32;
                slider_update(hwnd, |st| {
                    st.pos = val.clamp(st.lo, st.hi);
                });
                if wp.0 != 0 {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            TBM_GETPOS => LRESULT(slider_get(hwnd).pos as isize),
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let st = slider_get(hwnd);
                let enabled = IsWindowEnabled(hwnd).as_bool();
                scratch_paint(hdc, rc, |mem, local| {
                    with_gdi(|g| {
                        let _ = FillRect(mem, &local, g.br_card);
                        let (l, r, mid, rad) = slider_track_bounds(local);
                        let track = RECT { left: l, top: mid - px(2), right: r, bottom: mid + px(2) };
                        pill_cached(mem, track, g.br_border, g.pen_border, px(4));
                        let span = (st.hi - st.lo).max(1);
                        let x = l + (((r - l) as i64 * (st.pos - st.lo) as i64) / span as i64) as i32;
                        let fill_br = if enabled { g.br_accent } else { g.br_track_off };
                        let fill_pen = if enabled { g.pen_accent } else { g.pen_track_off };
                        if x > l {
                            pill_cached(mem, RECT { left: l, top: track.top, right: x, bottom: track.bottom }, fill_br, fill_pen, px(4));
                        }
                        let thumb_pen = if enabled { g.pen_accent_2 } else { g.pen_track_off };
                        let old_b = SelectObject(mem, HGDIOBJ(g.br_card.0));
                        let old_p = SelectObject(mem, HGDIOBJ(thumb_pen.0));
                        let _ = Ellipse(mem, x - rad, mid - rad, x + rad, mid + rad);
                        SelectObject(mem, old_b);
                        SelectObject(mem, old_p);
                    });
                });
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let _ = SetFocus(Some(hwnd));
                SetCapture(hwnd);
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let (l, r, _, _) = slider_track_bounds(rc);
                let x = (lp.0 as usize & 0xffff) as u16 as i16 as i32;
                let mut moved = false;
                slider_update(hwnd, |st| {
                    let next = slider_value_from_x(x, l, r, st.lo, st.hi);
                    st.dragging = true;
                    st.changed = false;
                    if next != st.pos {
                        st.pos = next;
                        st.changed = true;
                        moved = true;
                    }
                });
                if moved {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    notify_slider(hwnd, SB_THUMBTRACK.0 as u32);
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let st = slider_get(hwnd);
                if !st.dragging { return LRESULT(0); }
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let (l, r, _, _) = slider_track_bounds(rc);
                let x = (lp.0 as usize & 0xffff) as u16 as i16 as i32;
                let next = slider_value_from_x(x, l, r, st.lo, st.hi);
                if next != st.pos {
                    slider_update(hwnd, |s| {
                        s.pos = next;
                        s.changed = true;
                    });
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    notify_slider(hwnd, SB_THUMBTRACK.0 as u32);
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let st = slider_get(hwnd);
                if !st.dragging { return LRESULT(0); }
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let (l, r, _, _) = slider_track_bounds(rc);
                let x = (lp.0 as usize & 0xffff) as u16 as i16 as i32;
                let next = slider_value_from_x(x, l, r, st.lo, st.hi);
                let moved = next != st.pos;
                let was_changed = st.changed || moved;
                slider_update(hwnd, |s| {
                    s.dragging = false;
                    s.changed = false;
                    s.pos = next;
                });
                if moved {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                let _ = ReleaseCapture();
                if was_changed {
                    notify_slider(hwnd, SB_ENDSCROLL.0 as u32);
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                let key = hwnd.0 as isize;
                let should_end = SLIDERS.with(|s| {
                    if let Some(st) = s.borrow_mut().iter_mut().find(|st| st.hwnd == key) {
                        let was_dragging = std::mem::replace(&mut st.dragging, false);
                        let was_changed = std::mem::replace(&mut st.changed, false);
                        was_dragging && was_changed
                    } else {
                        false
                    }
                });
                if should_end {
                    notify_slider(hwnd, SB_ENDSCROLL.0 as u32);
                }
                LRESULT(0)
            }
            WM_KEYDOWN => {
                let st = slider_get(hwnd);
                let next = match wp.0 as u16 {
                    k if k == VK_LEFT.0 => (st.pos - 1).clamp(st.lo, st.hi),
                    k if k == VK_RIGHT.0 => (st.pos + 1).clamp(st.lo, st.hi),
                    k if k == VK_HOME.0 => st.lo,
                    k if k == VK_END.0 => st.hi,
                    _ => return DefWindowProcW(hwnd, msg, wp, lp),
                };
                if next != st.pos {
                    slider_update(hwnd, |s| s.pos = next);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    notify_slider(hwnd, SB_ENDSCROLL.0 as u32);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                SLIDERS.with(|s| s.borrow_mut().retain(|st| st.hwnd != hwnd.0 as isize));
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

fn shelf_styles_build() -> Vec<Style> {
    let Some(m) = snapshot() else { return Vec::new() };
    let mut styles = m.custom.clone();
    styles.reverse();
    styles.extend(Style::builtins().iter().cloned());
    styles
}

fn shelf_need(styles: &[Style]) -> u64 {
    let Some(m) = snapshot() else { return 0 };
    let mut h = fnv(0xcbf2_9ce4_8422_2325, m.current().id.as_bytes());
    for s in styles {
        h = fnv(h, &style_key(s).to_le_bytes());
    }
    h.max(1)
}

fn sync_bar(hwnd: HWND, bar: SCROLLBAR_CONSTANTS, pos: i32, page: i32, content: i32) {
    unsafe {
        let si = SCROLLINFO {
            cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
            fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
            nMin: 0,
            nMax: (content - 1).max(0),
            nPage: page.max(1) as u32,
            nPos: pos,
            nTrackPos: 0,
        };
        let _ = SetScrollInfo(hwnd, bar, &si, true);
    }
}

fn rebuild_shelf(hwnd: HWND) {
    let shelf = hwnd_of(&SHELF);
    if shelf.0.is_null() { return; }
    let styles = shelf_styles_build();
    let need = shelf_need(&styles);
    let can_del = snapshot().map(|m| !m.current().is_builtin()).unwrap_or(false);
    if SHELF_KEY.with(|k| k.get() == need) {
        unsafe { let _ = EnableWindow(dlg(hwnd, ID_DELETE), can_del); }
        return;
    }
    SHELF_KEY.with(|k| k.set(need));
    THUMBS.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.retain(|t| styles.iter().any(|s| s.id == t.id && style_key(s) == t.key));
    });
    let count = styles.len() as i32;
    SHELF_STYLES.with(|slot| *slot.borrow_mut() = styles);
    THUMBS_DIRTY.store(true, Ordering::Relaxed);
    let tile_w = px(86);
    SHELF_CONTENT.store(px(8) + count * tile_w, Ordering::Relaxed);
    unsafe {
        let mut rc = RECT::default();
        let _ = GetClientRect(shelf, &mut rc);
        let max = (SHELF_CONTENT.load(Ordering::Relaxed) - rc.right).max(0);
        if SHELF_SCROLL.load(Ordering::Relaxed) > max { SHELF_SCROLL.store(max, Ordering::Relaxed); }
        sync_bar(shelf, SB_HORZ, SHELF_SCROLL.load(Ordering::Relaxed), rc.right, SHELF_CONTENT.load(Ordering::Relaxed));
        let _ = EnableWindow(dlg(hwnd, ID_DELETE), can_del);
        let _ = InvalidateRect(Some(shelf), None, false);
    }
}

unsafe fn paint_shelf(hdc: HDC, rc: RECT) {
    unsafe {
        with_gdi(|g| { let _ = FillRect(hdc, &rc, g.br_card); });
        let cur_id = snapshot().map(|m| m.current().id.clone()).unwrap_or_default();
        let scroll = SHELF_SCROLL.load(Ordering::Relaxed);
        let hover = SHELF_HOVER.load(Ordering::Relaxed);
        let tile_w = px(86);
        let side = px(72);
        SHELF_STYLES.with(|slot| {
            let styles = slot.borrow();
            if styles.is_empty() { return; }
            let start = ((scroll - px(4)) / tile_w).max(0) as usize;
            let end = (((scroll + rc.right) / tile_w) + 2).clamp(0, styles.len() as i32) as usize;
            for (i, style) in styles.iter().enumerate().take(end).skip(start) {
                let x = px(4) + i as i32 * tile_w - scroll;
                let trc = RECT { left: x, top: px(2), right: x + tile_w - px(8), bottom: px(98) };
                if trc.right < 0 || trc.left > rc.right { continue; }
                let on = style.id == cur_id;
                let hov = hover == i as i32;
                with_gdi(|g| {
                    let (br, pen) = if on {
                        (g.br_accent_soft, g.pen_accent_border)
                    } else if hov {
                        (g.br_card_soft, g.pen_border)
                    } else {
                        (g.br_bg, g.pen_border)
                    };
                    pill_cached(hdc, trc, br, pen, px(14));
                });
                let left = trc.left + (trc.right - trc.left - side) / 2;
                let mut drew_thumb = false;
                THUMBS.with(|cache| {
                    if let Some(thumb) = cache.borrow().iter().find(|t| t.id == style.id)
                        && let Some(dib) = thumb.dib.as_ref()
                    {
                        with_gdi(|g| {
                            let old = SelectObject(g.blit_dc, HGDIOBJ(dib.bmp.0));
                            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, BlendFlags: 0 };
                            let _ = AlphaBlend(hdc, left, trc.top + px(2), side, side, g.blit_dc, 0, 0, dib.w, dib.h, blend);
                            SelectObject(g.blit_dc, old);
                        });
                        drew_thumb = true;
                    }
                });
                if !drew_thumb && style.animal == Animal::Picture && style.image_file.is_none() {
                    let mut text = wide(if style.emoji.is_empty() { "🐾" } else { &style.emoji });
                    let mut box_rc = RECT { left, top: trc.top + px(4), right: left + side, bottom: trc.top + px(4) + side };
                    let _ = SetBkMode(hdc, TRANSPARENT);
                    let _ = SetTextColor(hdc, COLORREF(COL_TEXT));
                    let old = SelectObject(hdc, HGDIOBJ(FONT_TITLE.with(|f| f.get()).0));
                    let _ = DrawTextW(hdc, &mut text, &mut box_rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    SelectObject(hdc, old);
                }
                let mut name = wide(&style.name);
                let mut nr = RECT { left: trc.left + px(2), top: trc.bottom - px(22), right: trc.right - px(2), bottom: trc.bottom - px(2) };
                let _ = SetBkMode(hdc, TRANSPARENT);
                let _ = SetTextColor(hdc, COLORREF(if on { COL_ACCENT } else { COL_TEXT }));
                let font = if on { FONT_BOLD.with(|f| f.get()) } else { FONT_SMALL.with(|f| f.get()) };
                let old = SelectObject(hdc, HGDIOBJ(font.0));
                let _ = DrawTextW(hdc, &mut name, &mut nr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                SelectObject(hdc, old);
            }
        });
    }
}

fn shelf_hit(x: i32, y: i32) -> Option<usize> {
    if y < px(2) || y > px(98) { return None; }
    let tile_w = px(86);
    let rx = x + SHELF_SCROLL.load(Ordering::Relaxed) - px(4);
    if rx < 0 { return None; }
    let idx = (rx / tile_w) as usize;
    if rx % tile_w > tile_w - px(8) { return None; }
    let len = SHELF_STYLES.with(|s| s.borrow().len());
    (idx < len).then_some(idx)
}

fn set_shelf_scroll(value: i32) {
    let shelf = hwnd_of(&SHELF);
    if shelf.0.is_null() { return; }
    unsafe {
        let mut rc = RECT::default();
        let _ = GetClientRect(shelf, &mut rc);
        let max = (SHELF_CONTENT.load(Ordering::Relaxed) - rc.right).max(0);
        let next = value.clamp(0, max);
        if next == SHELF_SCROLL.swap(next, Ordering::Relaxed) { return; }
        sync_bar(shelf, SB_HORZ, next, rc.right, SHELF_CONTENT.load(Ordering::Relaxed));
        let _ = InvalidateRect(Some(shelf), None, false);
        let _ = UpdateWindow(shelf);
    }
}

fn set_form_scroll(value: i32) {
    let form = hwnd_of(&FORM);
    if form.0.is_null() { return; }
    unsafe {
        let mut rc = RECT::default();
        let _ = GetClientRect(form, &mut rc);
        let max = (FORM_CONTENT.load(Ordering::Relaxed) - rc.bottom).max(0);
        let next = value.clamp(0, max);
        let prev = FORM_SCROLL.swap(next, Ordering::Relaxed);
        if next == prev { return; }
        sync_bar(form, SB_VERT, next, rc.bottom, FORM_CONTENT.load(Ordering::Relaxed));
        let _ = ScrollWindowEx(form, 0, prev - next, None, None, None, None, SW_SCROLLCHILDREN | SW_INVALIDATE);
        let _ = UpdateWindow(form);
    }
}

fn apply_lang(hwnd: HWND) {
    let tr = t();
    set_text(hwnd, ID_STYLE_TAB, tr.style);
    set_text(hwnd, ID_CURSOR_TAB, tr.cursor);
    set_text(hwnd, ID_BONES, tr.bones);
    set_text(hwnd, ID_DRAG, tr.drag);
    set_text(hwnd, ID_SURPRISE, tr.surprise);
    set_text(hwnd, ID_COPY, tr.copy);
    set_text(hwnd, ID_DELETE, tr.delete);
    for (i, act) in Act::ALL.iter().enumerate() {
        set_text(hwnd, ID_ACT0 + i, i18n::act(lang(), *act));
    }
    FORM_KEY.with(|k| k.set(0));
    SHELF_KEY.with(|k| k.set(0));
    LAST_THUMB_REFRESH.with(|c| c.set(None));
    rebuild_form(hwnd);
}

fn rebuild_form(hwnd: HWND) {
    let form = hwnd_of(&FORM);
    if form.0.is_null() { return; }
    let Some(m) = snapshot() else { return };
    let need = form_need(&m);
    let same = FORM_KEY.with(|k| k.get() == need);
    if !same {
        FORM_KEY.with(|k| k.set(need));
        unsafe { let _ = SendMessageW(form, WM_SETREDRAW, Some(WPARAM(0)), None); }
        clear_children(form, 300, 800);
        FORM_SCROLL.store(0, Ordering::Relaxed);
        let content = if TAB.load(Ordering::Relaxed) == 0 { build_style_form(form, m.current()) } else { build_cursor_form(form, &m) };
        FORM_CONTENT.store(content, Ordering::Relaxed);
        unsafe {
            let mut rc = RECT::default();
            let _ = GetClientRect(form, &mut rc);
            sync_bar(form, SB_VERT, 0, rc.bottom, content);
            let _ = SendMessageW(form, WM_SETREDRAW, Some(WPARAM(1)), None);
        }
    }
    sync_form(hwnd);
    rebuild_shelf(hwnd);
    refresh_thumb(hwnd);
    unsafe {
        if !same {
            let _ = RedrawWindow(Some(form), None, None, RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_UPDATENOW);
        }
        let _ = InvalidateRect(Some(dlg(hwnd, ID_STYLE_TAB)), None, false);
        let _ = InvalidateRect(Some(dlg(hwnd, ID_CURSOR_TAB)), None, false);
    }
}

fn color_of(_hwnd: HWND, id: usize) -> u32 {
    snapshot().map(|m| {
        let s = m.current();
        let hex = match id {
            ID_FUR => &s.fur, ID_FUR2 => &s.fur2, ID_INNER => &s.inner, ID_EYE => &s.eye, ID_PUPIL => &s.pupil,
            ID_WEAR_COLOR => &s.accessory_color, ID_OUTLINE => &s.outline, _ => &s.accent,
        };
        hex_to_colorref(hex)
    }).unwrap_or(0)
}

unsafe fn draw_item(hwnd: HWND, item: &DRAWITEMSTRUCT) {
    unsafe {
        let id = item.CtlID as usize;
        let rc = item.rcItem;
        let selected = item.itemState.0 & ODS_SELECTED.0 != 0;
        if matches!(id, ID_FUR | ID_FUR2 | ID_INNER | ID_EYE | ID_PUPIL | ID_WEAR_COLOR | ID_OUTLINE | ID_ACCENT) {
            let col = color_of(hwnd, id);
            scratch_paint(item.hDC, rc, |hdc, local| {
                with_gdi(|g| { let _ = FillRect(hdc, &local, g.br_card); });
                pill_bordered(hdc, local, col, COL_BORDER, px(20));
            });
            return;
        }
        if id == ID_POWER {
            let on = snapshot().map(|m| m.settings.enabled).unwrap_or(true);
            scratch_paint(item.hDC, rc, |hdc, local| {
                with_gdi(|g| {
                    let _ = FillRect(hdc, &local, g.br_bg);
                    let mut label = wide(if on { t().on } else { t().off });
                    let mut text_rc = RECT { left: 0, top: 0, right: local.right - px(54), bottom: local.bottom };
                    let _ = SetBkMode(hdc, TRANSPARENT);
                    let _ = SetTextColor(hdc, COLORREF(if on { COL_TEXT } else { COL_MUTED }));
                    let font = FONT_BOLD.with(|f| f.get());
                    let old = SelectObject(hdc, HGDIOBJ(font.0));
                    let _ = DrawTextW(hdc, &mut label, &mut text_rc, DT_VCENTER | DT_SINGLELINE);
                    SelectObject(hdc, old);
                    let track = RECT { left: local.right - px(46), top: (local.bottom - px(26)) / 2, right: local.right, bottom: (local.bottom + px(26)) / 2 };
                    pill_cached(hdc, track, if on { g.br_accent } else { g.br_track_off }, if on { g.pen_accent } else { g.pen_track_off }, px(26));
                    let knob = px(20);
                    let kx = if on { track.right - knob - px(3) } else { track.left + px(3) };
                    let ky = track.top + (track.bottom - track.top - knob) / 2;
                    let old_b = SelectObject(hdc, HGDIOBJ(g.br_card.0));
                    let old_p = SelectObject(hdc, GetStockObject(NULL_PEN));
                    let _ = Ellipse(hdc, kx, ky, kx + knob, ky + knob);
                    SelectObject(hdc, old_b);
                    SelectObject(hdc, old_p);
                });
            });
            return;
        }
        let active = match id {
            ID_STYLE_TAB => TAB.load(Ordering::Relaxed) == 0,
            ID_CURSOR_TAB => TAB.load(Ordering::Relaxed) == 1,
            ID_BONES => PREVIEW.with(|p| p.borrow().as_ref().map(|p| p.bones).unwrap_or(false)),
            n if (ID_ACT0..ID_ACT0 + Act::ALL.len()).contains(&n) => PLAYING.load(Ordering::Relaxed) == Act::ALL[n - ID_ACT0] as i32,
            _ => false,
        };
        let disabled = item.itemState.0 & windows::Win32::UI::Controls::ODS_DISABLED.0 != 0;
        let danger = id == ID_DELETE && !disabled;
        let mut text = [0u16; 64];
        let n = GetWindowTextW(item.hwndItem, &mut text);
        scratch_paint(item.hDC, rc, |hdc, mut local| {
            with_gdi(|g| {
                let _ = FillRect(hdc, &local, g.br_bg);
                let (br, pen, fg) = if active {
                    (g.br_accent, g.pen_accent, COL_WHITE)
                } else if danger {
                    (if selected { g.br_danger_sel } else { g.br_danger_soft }, g.pen_danger, COL_DANGER)
                } else if disabled {
                    (g.br_card_soft, g.pen_border, COL_DISABLED)
                } else {
                    (if selected { g.br_card_soft } else { g.br_card }, g.pen_border, COL_TEXT)
                };
                pill_cached(hdc, local, br, pen, px(26));
                let mut label = text[..n as usize].to_vec();
                let _ = SetBkMode(hdc, TRANSPARENT);
                let _ = SetTextColor(hdc, COLORREF(fg));
                let font = if active { FONT_BOLD.with(|f| f.get()) } else { FONT.with(|f| f.get()) };
                let old = SelectObject(hdc, HGDIOBJ(font.0));
                let _ = DrawTextW(hdc, &mut label, &mut local, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                SelectObject(hdc, old);
            });
        });
    }
}

unsafe extern "system" fn preview_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_LBUTTONDOWN => {
                let x = (lp.0 as i32 & 0xffff) as i16 as i32;
                PREVIEW.with(|p| { if let Some(p) = p.borrow_mut().as_mut() { p.drag = Some(x); } });
                let _ = SetCapture(hwnd);
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                PREVIEW.with(|cell| {
                    if let Some(p) = cell.borrow_mut().as_mut() && let Some(prev) = p.drag {
                        let x = (lp.0 as i32 & 0xffff) as i16 as i32;
                        p.anim.heading = crate::pose::wrap_angle(p.anim.heading + (x - prev) as f32 * 0.014);
                        p.drag = Some(x);
                    }
                });
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                PREVIEW.with(|p| { if let Some(p) = p.borrow_mut().as_mut() { p.drag = None; } });
                let _ = ReleaseCapture();
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                buffered(hwnd, |hdc, rc| paint_preview(hdc, rc));
                LRESULT(0)
            }
            WM_DESTROY => { drop_buf(hwnd); LRESULT(0) }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

unsafe fn forward(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe { SendMessageW(GetParent(hwnd).unwrap_or_default(), msg, Some(wp), Some(lp)) }
}

fn track_pos(hwnd: HWND, bar: SCROLLBAR_CONSTANTS) -> i32 {
    unsafe {
        let mut si = SCROLLINFO { cbSize: std::mem::size_of::<SCROLLINFO>() as u32, fMask: SIF_TRACKPOS, ..Default::default() };
        let _ = GetScrollInfo(hwnd, bar, &mut si);
        si.nTrackPos
    }
}

unsafe extern "system" fn form_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_COMMAND | WM_HSCROLL | WM_DRAWITEM | WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORBTN | WM_CTLCOLORLISTBOX => forward(hwnd, msg, wp, lp),
            WM_ERASEBKGND => LRESULT(1),
            WM_VSCROLL => {
                let code = (wp.0 as u32) & 0xffff;
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let page = rc.bottom.max(1);
                let cur = FORM_SCROLL.load(Ordering::Relaxed);
                let next = match code {
                    x if x == SB_LINEUP.0 as u32 => cur - px(24),
                    x if x == SB_LINEDOWN.0 as u32 => cur + px(24),
                    x if x == SB_PAGEUP.0 as u32 => cur - page,
                    x if x == SB_PAGEDOWN.0 as u32 => cur + page,
                    x if x == SB_THUMBTRACK.0 as u32 || x == SB_THUMBPOSITION.0 as u32 => track_pos(hwnd, SB_VERT),
                    x if x == SB_TOP.0 as u32 => 0,
                    x if x == SB_BOTTOM.0 as u32 => FORM_CONTENT.load(Ordering::Relaxed),
                    _ => cur,
                };
                set_form_scroll(next);
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wp.0 as u32) >> 16) as i16 as i32;
                set_form_scroll(FORM_SCROLL.load(Ordering::Relaxed) - delta / 4);
                LRESULT(0)
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                let _ = FillRect(hdc, &ps.rcPaint, BRUSH_CARD.with(|b| b.get()));
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_DESTROY => LRESULT(0),
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

unsafe extern "system" fn shelf_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_ERASEBKGND => LRESULT(1),
            WM_LBUTTONDOWN => {
                let x = (lp.0 as i32 & 0xffff) as i16 as i32;
                let y = ((lp.0 as i32 >> 16) & 0xffff) as i16 as i32;
                if let Some(idx) = shelf_hit(x, y) {
                    let chosen = SHELF_STYLES.with(|s| s.borrow().get(idx).map(|st| st.id.clone()));
                    if let Some(id) = chosen {
                        edit(|m| m.select(&id));
                        rebuild_form(hwnd_of(&STUDIO));
                    }
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let x = (lp.0 as i32 & 0xffff) as i16 as i32;
                let y = ((lp.0 as i32 >> 16) & 0xffff) as i16 as i32;
                let next = shelf_hit(x, y).map_or(-1, |i| i as i32);
                if SHELF_HOVER.swap(next, Ordering::Relaxed) != next {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                if !SHELF_TRACK.swap(true, Ordering::Relaxed) {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                SHELF_TRACK.store(false, Ordering::Relaxed);
                if SHELF_HOVER.swap(-1, Ordering::Relaxed) != -1 {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSEWHEEL | WM_HSCROLL => {
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let cur = SHELF_SCROLL.load(Ordering::Relaxed);
                let next = if msg == WM_MOUSEWHEEL {
                    let delta = ((wp.0 as u32) >> 16) as i16 as i32;
                    cur - delta / 2
                } else {
                    let code = (wp.0 as u32) & 0xffff;
                    match code {
                        x if x == SB_LINELEFT.0 as u32 => cur - px(40),
                        x if x == SB_LINERIGHT.0 as u32 => cur + px(40),
                        x if x == SB_PAGELEFT.0 as u32 => cur - rc.right,
                        x if x == SB_PAGERIGHT.0 as u32 => cur + rc.right,
                        x if x == SB_THUMBTRACK.0 as u32 || x == SB_THUMBPOSITION.0 as u32 => track_pos(hwnd, SB_HORZ),
                        _ => cur,
                    }
                };
                set_shelf_scroll(next);
                LRESULT(0)
            }
            WM_PAINT => {
                buffered(hwnd, |hdc, rc| paint_shelf(hdc, rc));
                LRESULT(0)
            }
            WM_DESTROY => { drop_buf(hwnd); LRESULT(0) }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

unsafe fn handle_command(hwnd: HWND, wp: WPARAM) {
    unsafe {
        let id = wp.0 & 0xffff;
        let code = (wp.0 >> 16) as u32;
        if FILLING.load(Ordering::Relaxed) { return; }
        match id {
            ID_POWER => {
                edit(|m| m.settings.enabled = !m.settings.enabled);
                sync_form(hwnd);
            }
            ID_BONES => {
                PREVIEW.with(|p| { if let Some(p) = p.borrow_mut().as_mut() { p.bones = !p.bones; } });
                let _ = InvalidateRect(Some(dlg(hwnd, ID_PREVIEW)), None, false);
                let _ = InvalidateRect(Some(dlg(hwnd, ID_BONES)), None, false);
            }
            ID_STYLE_TAB => { TAB.store(0, Ordering::Relaxed); rebuild_form(hwnd); }
            ID_CURSOR_TAB => { TAB.store(1, Ordering::Relaxed); rebuild_form(hwnd); }
            ID_COPY => { edit(|m| m.duplicate()); rebuild_form(hwnd); }
            ID_SURPRISE => { edit(|m| m.add(Style::random())); rebuild_form(hwnd); }
            ID_DELETE => {
                if let Some(m) = snapshot() {
                    if m.current().is_builtin() { return; }
                    let name = m.current().name.clone();
                    let text = wide(&t().delete_ask.replace("{name}", &name));
                    if MessageBoxW(Some(hwnd), PCWSTR(text.as_ptr()), PCWSTR(wide(t().delete_title).as_ptr()), MB_OKCANCEL | MB_ICONWARNING) == IDOK {
                        let id = m.settings.selected;
                        edit(|m| m.remove(&id));
                        rebuild_form(hwnd);
                    }
                }
            }
            ID_PICTURE => {
                let mut file = [0u16; 260];
                let mut ofn = OPENFILENAMEW {
                    lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
                    hwndOwner: hwnd,
                    lpstrFilter: w!("Pictures\0*.png;*.jpg;*.jpeg;*.gif;*.bmp\0\0"),
                    lpstrFile: windows::core::PWSTR(file.as_mut_ptr()),
                    nMaxFile: file.len() as u32,
                    Flags: OFN_FILEMUSTEXIST,
                    ..Default::default()
                };
                if GetOpenFileNameW(&mut ofn).as_bool() {
                    let path = String::from_utf16_lossy(&file[..file.iter().position(|c| *c == 0).unwrap_or(0)]);
                    edit(|m| m.edit(|s| { s.animal = Animal::Picture; s.image_file = Some(path); }));
                    rebuild_form(hwnd);
                }
            }
            ID_NAME if code == EN_CHANGE => {
                let v = text_of(hwnd, ID_NAME);
                edit(|m| m.edit(|s| s.name = v));
                SHELF_KEY.with(|k| k.set(0));
                rebuild_shelf(hwnd);
            }
            ID_WORD if code == EN_CHANGE => { let v = text_of(hwnd, ID_WORD); edit(|m| m.edit(|s| s.word = v.chars().take(10).collect())); }
            ID_EMOJI if code == EN_CHANGE => { let v = text_of(hwnd, ID_EMOJI); edit(|m| m.edit(|s| { s.emoji = v; s.image_file = None; })); SHELF_KEY.with(|k| k.set(0)); rebuild_shelf(hwnd); refresh_thumb(hwnd); }
            ID_ANIMAL if code == CBN_SELCHANGE => {
                let i = combo(hwnd, ID_ANIMAL).max(0) as usize;
                if let Some(a) = Animal::ALL.get(i).copied() {
                    edit(|m| m.edit(|s| {
                        if s.word == s.animal.word() { s.word = a.word().to_string(); }
                        if a == Animal::Fox { s.fluff = 2.4; } else if s.animal == Animal::Fox { s.fluff = 1.0; }
                        s.animal = a;
                    }));
                    rebuild_form(hwnd);
                }
            }
            ID_PATTERN if code == CBN_SELCHANGE => {
                if let Some(p) = Pattern::from_u8(combo(hwnd, ID_PATTERN).max(0) as u8) {
                    edit(|m| m.edit(|s| s.pattern = p));
                    rebuild_form(hwnd);
                }
            }
            ID_WEAR if code == CBN_SELCHANGE => {
                let i = combo(hwnd, ID_WEAR).max(0) as usize;
                if let Some(a) = Accessory::ALL.get(i).copied() {
                    edit(|m| m.edit(|s| s.accessory = a));
                    rebuild_form(hwnd);
                }
            }
            ID_LANG if code == CBN_SELCHANGE => {
                if let Some(next) = Lang::ALL.get(combo(hwnd, ID_LANG).max(0) as usize).copied() {
                    LANG.store(next.index(), Ordering::Relaxed);
                    edit(|m| m.settings.lang = next.code().to_string());
                    apply_lang(hwnd);
                }
            }
            ID_NOSE => edit(|m| m.edit(|s| s.nose = checked(hwnd, ID_NOSE))),
            ID_HIDE | ID_DOT | ID_TYPE | ID_FOLLOW_CARET | ID_NAPS | ID_SOUNDS => {
                let hide_pointer = checked(hwnd, ID_HIDE);
                let show_dot = checked(hwnd, ID_DOT);
                let mut hide_typing = checked(hwnd, ID_TYPE);
                let mut follow_caret = checked(hwnd, ID_FOLLOW_CARET);
                if id == ID_TYPE && hide_typing { follow_caret = false; }
                if id == ID_FOLLOW_CARET && follow_caret { hide_typing = false; }
                let naps = checked(hwnd, ID_NAPS);
                let sounds = checked(hwnd, ID_SOUNDS);
                edit(|m| {
                    m.settings.hide_pointer = hide_pointer;
                    m.settings.show_dot = show_dot;
                    m.settings.hide_typing = hide_typing;
                    m.settings.follow_caret = follow_caret;
                    m.settings.naps = naps;
                    m.settings.sounds = sounds;
                });
                sync_form(hwnd);
            }
            ID_LOGIN => {
                crate::platform::set_autostart(checked(hwnd, ID_LOGIN));
                sync_autostart();
            }
            ID_FUR | ID_FUR2 | ID_INNER | ID_EYE | ID_PUPIL | ID_WEAR_COLOR | ID_OUTLINE | ID_ACCENT => {
                let current = snapshot().map(|m| {
                    let s = m.current();
                    match id {
                        ID_FUR => s.fur.clone(), ID_FUR2 => s.fur2.clone(), ID_INNER => s.inner.clone(), ID_EYE => s.eye.clone(), ID_PUPIL => s.pupil.clone(),
                        ID_WEAR_COLOR => s.accessory_color.clone(), ID_OUTLINE => s.outline.clone(), _ => s.accent.clone(),
                    }
                }).unwrap_or_else(|| "000000".into());
                if let Some(hex) = pick_color(hwnd, &current) {
                    edit(|m| m.edit(|s| match id {
                        ID_FUR => s.fur = hex,
                        ID_FUR2 => s.fur2 = hex,
                        ID_INNER => s.inner = hex,
                        ID_EYE => s.eye = hex,
                        ID_PUPIL => s.pupil = hex,
                        ID_WEAR_COLOR => s.accessory_color = hex,
                        ID_OUTLINE => s.outline = hex,
                        _ => s.accent = hex,
                    }));
                    rebuild_form(hwnd);
                }
            }
            n if (ID_ACT0..ID_ACT0 + Act::ALL.len()).contains(&n) => {
                let act = Act::ALL[n - ID_ACT0];
                PLAYING.store(act as i32, Ordering::Relaxed);
                PREVIEW.with(|p| { if let Some(p) = p.borrow_mut().as_mut() { p.anim.play(act, true); } });
                for i in 0..Act::ALL.len() { let _ = InvalidateRect(Some(dlg(hwnd, ID_ACT0 + i)), None, false); }
            }
            _ => {}
        }
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_COMMAND => { handle_command(hwnd, wp); LRESULT(0) }
            WM_DRAWITEM => {
                if lp.0 != 0 { draw_item(hwnd, &*(lp.0 as *const DRAWITEMSTRUCT)); }
                LRESULT(1)
            }
            WM_HSCROLL => {
                if FILLING.load(Ordering::Relaxed) || lp.0 == 0 { return LRESULT(0); }
                let id = GetDlgCtrlID(HWND(lp.0 as *mut _)) as usize;
                let raw = slider_pos(hwnd, id);
                let v = raw as f32 / 100.0;
                let is_style = match id {
                    ID_EYE_SIZE => { edit(|m| m.edit(|s| s.eye_size = v)); true }
                    ID_PUPIL_SIZE => { edit(|m| m.edit(|s| s.pupil_size = v)); true }
                    ID_CHUB => { edit(|m| m.edit(|s| s.chub = v)); true }
                    ID_HEAD => { edit(|m| m.edit(|s| s.head = v)); true }
                    ID_EARS => { edit(|m| m.edit(|s| s.ears = v)); true }
                    ID_TAIL => { edit(|m| m.edit(|s| s.tail = v)); true }
                    ID_FLUFF => { edit(|m| m.edit(|s| s.fluff = v)); true }
                    ID_OUTLINE_W => { edit(|m| m.edit(|s| s.outline_width = v)); true }
                    ID_SIZE => { edit(|m| m.settings.size = raw as f64); false }
                    ID_OPACITY => { edit(|m| m.settings.opacity = raw as f64 / 100.0); false }
                    ID_VOLUME => { edit(|m| m.settings.sound_volume = raw as f64 / 100.0); false }
                    ID_RUN => { edit(|m| m.settings.run_speed = raw as f64 / 100.0); false }
                    _ => false,
                };
                if is_style {
                    let now = std::time::Instant::now();
                    if (wp.0 as u32) & 0xffff == SB_ENDSCROLL.0 as u32 {
                        LAST_THUMB_REFRESH.with(|c| c.set(Some(now)));
                        rebuild_shelf(hwnd);
                        refresh_thumb(hwnd);
                    } else {
                        let due = LAST_THUMB_REFRESH.with(|c| {
                            c.get().is_none_or(|prev| now.duration_since(prev) >= std::time::Duration::from_millis(120))
                        });
                        if due {
                            LAST_THUMB_REFRESH.with(|c| c.set(Some(now)));
                            refresh_thumb(hwnd);
                        }
                    }
                }
                LRESULT(0)
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORBTN => {
                let hdc = HDC(wp.0 as *mut _);
                let id = GetDlgCtrlID(HWND(lp.0 as *mut _));
                let card = (300..800).contains(&id);
                SetBkColor(hdc, COLORREF(if card { COL_CARD } else { COL_BG }));
                let soft = id == ID_DRAG as i32 || (700..800).contains(&id);
                SetTextColor(hdc, COLORREF(if soft { COL_MUTED } else { COL_TEXT }));
                let brush = if card { BRUSH_CARD.with(|b| b.get()) } else { BRUSH_PAGE.with(|b| b.get()) };
                LRESULT(brush.0 as isize)
            }
            WM_MOUSEWHEEL => {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let form = hwnd_of(&FORM);
                let shelf = hwnd_of(&SHELF);
                let mut fr = RECT::default();
                let mut sr = RECT::default();
                let _ = GetWindowRect(form, &mut fr);
                let _ = GetWindowRect(shelf, &mut sr);
                if pt.x >= fr.left && pt.x < fr.right && pt.y >= fr.top && pt.y < fr.bottom {
                    let _ = SendMessageW(form, WM_MOUSEWHEEL, Some(wp), Some(lp));
                } else if pt.x >= sr.left && pt.x < sr.right && pt.y >= sr.top && pt.y < sr.bottom {
                    let _ = SendMessageW(shelf, WM_MOUSEWHEEL, Some(wp), Some(lp));
                }
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                buffered(hwnd, |hdc, rc| {
                    with_gdi(|g| {
                        let _ = FillRect(hdc, &rc, g.br_bg);
                        for slot in [&FORM, &SHELF] {
                            let child = hwnd_of(slot);
                            if !child.0.is_null() {
                                let mut cr = RECT::default();
                                let _ = GetWindowRect(child, &mut cr);
                                let mut tl = POINT { x: cr.left, y: cr.top };
                                let mut br = POINT { x: cr.right, y: cr.bottom };
                                let _ = windows::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut tl);
                                let _ = windows::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut br);
                                pill_cached(
                                    hdc,
                                    RECT { left: tl.x - px(4), top: tl.y - px(4), right: br.x + px(4), bottom: br.y + px(4) },
                                    g.br_card,
                                    g.pen_border,
                                    px(16),
                                );
                            }
                        }
                        BADGE.with(|badge| {
                            if let Some(dib) = badge.borrow().as_ref() {
                                let old = SelectObject(g.blit_dc, HGDIOBJ(dib.bmp.0));
                                let _ = BitBlt(hdc, px(20), px(14), dib.w, dib.h, Some(g.blit_dc), 0, 0, SRCCOPY);
                                SelectObject(g.blit_dc, old);
                            }
                        });
                    });
                    let mut title = wide("PawCursor");
                    let mut trc = RECT { left: px(62), top: px(14), right: px(280), bottom: px(46) };
                    let _ = SetBkMode(hdc, TRANSPARENT);
                    let _ = SetTextColor(hdc, COLORREF(COL_TEXT));
                    let font = FONT_TITLE.with(|f| f.get());
                    let old = SelectObject(hdc, HGDIOBJ(font.0));
                    let _ = DrawTextW(hdc, &mut title, &mut trc, DT_SINGLELINE | DT_VCENTER);
                    let mut styles = wide(t().styles);
                    let mut sr = RECT { left: px(20), top: px(624), right: px(160), bottom: px(652) };
                    SelectObject(hdc, HGDIOBJ(FONT_BOLD.with(|f| f.get()).0));
                    let _ = DrawTextW(hdc, &mut styles, &mut sr, DT_SINGLELINE | DT_VCENTER);
                    SelectObject(hdc, old);
                });
                LRESULT(0)
            }
            WM_ENTERSIZEMOVE => { crate::overlay::set_modal_timer(true); LRESULT(0) }
            WM_EXITSIZEMOVE => { crate::overlay::set_modal_timer(false); LRESULT(0) }
            WM_DESTROY => {
                drop_buf(hwnd);
                STUDIO.store(0, Ordering::Relaxed);
                FORM.store(0, Ordering::Relaxed);
                SHELF.store(0, Ordering::Relaxed);
                PREVIEW.with(|p| *p.borrow_mut() = None);
                THUMBS.with(|t| t.borrow_mut().clear());
                SHELF_STYLES.with(|s| s.borrow_mut().clear());
                BADGE.with(|b| *b.borrow_mut() = None);
                BADGE_KEY.with(|k| k.set(0));
                BUFS.with(|b| b.borrow_mut().clear());
                SLIDERS.with(|s| s.borrow_mut().clear());
                LAST_THUMB_REFRESH.with(|c| c.set(None));
                SCRATCH.with(|s| *s.borrow_mut() = None);
                GDI.with(|g| *g.borrow_mut() = None);
                STUDIO_ICON.with(|ic| {
                    let old = ic.replace(HICON(std::ptr::null_mut()));
                    if !old.0.is_null() { let _ = DestroyIcon(old); }
                });
                crate::platform::trim_working_set();
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

fn pill(parent: HWND, text: &str, x: i32, y: i32, w: i32, h: i32, id: usize) -> HWND {
    create(parent, "BUTTON", text, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_OWNERDRAW as u32), x, y, w, h, id)
}

pub fn open(m: &Model) {
    if is_open() {
        let hwnd = hwnd_of(&STUDIO);
        unsafe { let _ = ShowWindow(hwnd, SW_SHOW); let _ = SetForegroundWindow(hwnd); }
        return;
    }
    *state().lock().unwrap() = Some(m.clone());
    DIRTY.store(false, Ordering::Relaxed);
    TAB.store(0, Ordering::Relaxed);
    PLAYING.store(Act::Idle as i32, Ordering::Relaxed);
    FORM_SCROLL.store(0, Ordering::Relaxed);
    SHELF_SCROLL.store(0, Ordering::Relaxed);
    SHELF_HOVER.store(-1, Ordering::Relaxed);
    SHELF_TRACK.store(false, Ordering::Relaxed);
    THUMBS_DIRTY.store(true, Ordering::Relaxed);
    LANG.store(Lang::parse(&m.settings.lang).index(), Ordering::Relaxed);
    FORM_KEY.with(|k| k.set(0));
    SHELF_KEY.with(|k| k.set(0));
    LAST_THUMB_REFRESH.with(|c| c.set(None));
    let z = crate::platform::dpi_scale(200, 200);
    let next_scale = (z * 100.0).round() as i32;
    let prev_scale = SCALE.swap(next_scale, Ordering::Relaxed);
    unsafe {
        let reset_font = |cell: &std::cell::Cell<HFONT>, h: HFONT| {
            let old = cell.replace(h);
            if !old.0.is_null() { let _ = DeleteObject(HGDIOBJ(old.0)); }
        };
        if prev_scale != next_scale || FONT.with(|f| f.get().0.is_null()) {
            let face = wide("Segoe UI");
            FONT.with(|f| reset_font(f, CreateFontW(px(15), 0, 0, 0, FW_NORMAL.0 as i32, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32, PCWSTR(face.as_ptr()))));
            FONT_BOLD.with(|f| reset_font(f, CreateFontW(px(15), 0, 0, 0, FW_SEMIBOLD.0 as i32, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32, PCWSTR(face.as_ptr()))));
            FONT_TITLE.with(|f| reset_font(f, CreateFontW(px(19), 0, 0, 0, FW_BOLD.0 as i32, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32, PCWSTR(face.as_ptr()))));
            FONT_SMALL.with(|f| reset_font(f, CreateFontW(px(14), 0, 0, 0, FW_NORMAL.0 as i32, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32, PCWSTR(face.as_ptr()))));
        }
        let brush = BRUSH_PAGE.with(|b| {
            if b.get().0.is_null() { b.set(CreateSolidBrush(COLORREF(COL_BG))); }
            b.get()
        });
        BRUSH_CARD.with(|b| {
            if b.get().0.is_null() { b.set(CreateSolidBrush(COLORREF(COL_CARD))); }
        });
        let hinst = windows::Win32::Foundation::HINSTANCE(crate::platform::module().0);
        for (name, proc) in [("PawCursorStudio", proc as _), ("PawCursorPreview", preview_proc as _), ("PawCursorForm", form_proc as _), ("PawCursorShelf", shelf_proc as _), ("PawCursorSlider", slider_proc as _)] {
            let cls = wide(name);
            let _ = RegisterClassExW(&WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(proc),
                hInstance: hinst,
                hbrBackground: brush,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: PCWSTR(cls.as_ptr()),
                ..Default::default()
            });
        }
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let mut rc = RECT { left: 0, top: 0, right: px(980), bottom: px(786) };
        let _ = AdjustWindowRectEx(&mut rc, style, false, WINDOW_EX_STYLE(0));
        let ww = rc.right - rc.left;
        let wh = rc.bottom - rc.top;
        let sx = GetSystemMetrics(SM_CXSCREEN);
        let sy = GetSystemMetrics(SM_CYSCREEN);
        let cls = wide("PawCursorStudio");
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), PCWSTR(cls.as_ptr()), w!("PawCursor"), style, (sx - ww) / 2, (sy - wh) / 2, ww, wh, None, None, Some(hinst), None).unwrap_or_default();
        let icon = crate::overlay::app_icon();
        STUDIO_ICON.with(|ic| {
            let old = ic.replace(icon);
            if !old.0.is_null() { let _ = DestroyIcon(old); }
        });
        let _ = SendMessageW(hwnd, WM_SETICON, Some(WPARAM(ICON_SMALL as usize)), Some(LPARAM(icon.0 as isize)));
        let _ = SendMessageW(hwnd, WM_SETICON, Some(WPARAM(ICON_BIG as usize)), Some(LPARAM(icon.0 as isize)));
        STUDIO.store(hwnd.0 as isize, Ordering::Relaxed);
        let tr = t();
        create(hwnd, "COMBOBOX", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | CBS_DROPDOWNLIST as u32), px(668), px(14), px(168), px(160), ID_LANG);
        pill(hwnd, tr.on, px(848), px(14), px(112), px(30), ID_POWER);
        let preview_hwnd = create(hwnd, "PawCursorPreview", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0), px(20), px(54), px(612), px(320), ID_PREVIEW);
        create(hwnd, "STATIC", tr.drag, WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0), px(214), px(385), px(110), px(22), ID_DRAG);
        pill(hwnd, tr.bones, px(328), px(380), text_w(tr.bones).max(px(108)), px(30), ID_BONES);
        let left = px(20);
        let pane = px(612);
        let mut rows: Vec<Vec<(usize, i32)>> = vec![Vec::new()];
        let mut row_w = 0;
        for (i, act) in Act::ALL.iter().enumerate() {
            let label = i18n::act(lang(), *act);
            let w = text_w(label).max(px(48));
            if row_w + w + px(6) > pane && !rows.last().unwrap().is_empty() {
                rows.push(Vec::new());
                row_w = 0;
            }
            rows.last_mut().unwrap().push((i, w));
            row_w += w + px(6);
        }
        let mut y = px(424);
        for row in rows {
            let total: i32 = row.iter().map(|r| r.1).sum::<i32>() + px(6) * (row.len() as i32 - 1).max(0);
            let mut x = left + (pane - total) / 2;
            for (i, w) in row {
                pill(hwnd, i18n::act(lang(), Act::ALL[i]), x, y, w, px(30), ID_ACT0 + i);
                x += w + px(6);
            }
            y += px(34);
        }
        pill(hwnd, tr.style, px(650), px(54), px(150), px(30), ID_STYLE_TAB);
        pill(hwnd, tr.cursor, px(806), px(54), px(150), px(30), ID_CURSOR_TAB);
        let form = create(hwnd, "PawCursorForm", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_VSCROLL.0 | WS_CLIPCHILDREN.0), px(654), px(94), px(298), px(518), 0);
        FORM.store(form.0 as isize, Ordering::Relaxed);
        pill(hwnd, tr.surprise, px(648), px(624), text_w(tr.surprise).max(px(96)), px(30), ID_SURPRISE);
        pill(hwnd, tr.copy, px(752), px(624), text_w(tr.copy).max(px(112)), px(30), ID_COPY);
        pill(hwnd, tr.delete, px(884), px(624), text_w(tr.delete).max(px(76)), px(30), ID_DELETE);
        let shelf = create(hwnd, "PawCursorShelf", "", WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_HSCROLL.0 | WS_CLIPCHILDREN.0), px(24), px(660), px(932), px(112), 0);
        SHELF.store(shelf.0 as isize, Ordering::Relaxed);
        PREVIEW.with(|p| *p.borrow_mut() = Some(Preview { renderer: Renderer::new(), anim: Animator::default(), hwnd: preview_hwnd, drag: None, bones: false, lines: Vec::new() }));
        rebuild_form(hwnd);
        refresh_thumb(hwnd);
        let _ = ShowWindow(hwnd, SW_SHOW);
    }
}

pub fn tick(dt: f32, model: &Model) {
    if !is_open() { return; }
    let hwnd = hwnd_of(&STUDIO);
    if unsafe { IsIconic(hwnd).as_bool() } { return; }
    let style = model.current();
    PREVIEW.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(p) = guard.as_mut() else { return };
        if THUMBS_DIRTY.load(Ordering::Relaxed) {
            let cur_key = style_key(style);
            let mut pending = false;
            if BADGE_KEY.with(|k| k.get() != cur_key) {
                render_badge_with(&mut p.renderer, style);
                BADGE_KEY.with(|k| k.set(cur_key));
                unsafe {
                    let rc = RECT { left: px(20), top: px(12), right: px(56), bottom: px(48) };
                    let _ = InvalidateRect(Some(hwnd), Some(&rc), false);
                }
            }
            let mut rendered = 0;
            SHELF_STYLES.with(|slot| {
                let styles = slot.borrow();
                for s in styles.iter() {
                    let key = style_key(s);
                    let missing = THUMBS.with(|cache| !cache.borrow().iter().any(|t| t.id == s.id && t.key == key));
                    if missing {
                        if rendered >= 2 {
                            pending = true;
                            break;
                        }
                        let dib = render_thumb_with(&mut p.renderer, s);
                        THUMBS.with(|cache| {
                            let mut cache = cache.borrow_mut();
                            cache.retain(|t| t.id != s.id);
                            cache.push(Thumb { id: s.id.clone(), key, dib });
                        });
                        rendered += 1;
                    }
                }
            });
            if rendered > 0 {
                let shelf = hwnd_of(&SHELF);
                if !shelf.0.is_null() {
                    unsafe { let _ = InvalidateRect(Some(shelf), None, false); }
                }
            }
            if !pending {
                THUMBS_DIRTY.store(false, Ordering::Relaxed);
            }
        }
        p.anim.gait = if matches!(p.anim.act, Act::Run | Act::Drag) { 2.7 } else { 1.5 };
        p.anim.step(dt.clamp(0.001, 0.05));
        if p.anim.act.duration().is_some() && p.anim.finished() {
            p.anim.play(Act::Idle, false);
            PLAYING.store(Act::Idle as i32, Ordering::Relaxed);
            unsafe {
                for i in 0..Act::ALL.len() {
                    let _ = InvalidateRect(Some(dlg(hwnd, ID_ACT0 + i)), None, false);
                }
            }
        }
        let scale = px(436) as f32 / CANVAS_W;
        let w = (CANVAS_W * scale).ceil() as u32;
        let h = (CANVAS_H * scale).ceil() as u32;
        let drawn = if style.animal == Animal::Picture {
            let ok = p.renderer.draw_sticker(style, p.anim.pose, p.anim.heading + p.anim.spin(), w, h, scale);
            if ok {
                p.renderer.draw_fx(p.anim.act, p.anim.t, p.anim.time, glam::Vec2::new(ORIGIN_U.x, ORIGIN_U.y + 52.0), &style.accent, scale);
                p.lines.clear();
            }
            ok
        } else {
            let spinner = if p.anim.act == Act::Loading { frac(p.anim.time * 1.1) } else { -1.0 };
            let rig = build_rig(p.anim.pose, style, p.anim.heading + p.anim.spin(), p.anim.eyes(), spinner, p.anim.time, 0.0);
            let ok = p.renderer.draw(&rig.prims, &rig.u, w, h, scale);
            if ok {
                p.renderer.draw_fx(p.anim.act, p.anim.t, p.anim.time, glam::Vec2::new(rig.u.head_c[0], rig.u.head_c[1]), &style.accent, scale);
                p.lines = rig.bones;
            }
            ok
        };
        if drawn {
            unsafe { let _ = InvalidateRect(Some(p.hwnd), None, false); }
        }
    });
}
