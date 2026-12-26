use std::cell::Cell;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::thread::JoinHandle;
use windows::Win32::{
    Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HMODULE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Media::Audio::{IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender},
    Media::Audio::Endpoints::IAudioEndpointVolume,
    System::Com::{
        CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
        CoUninitialize,
    },
    System::LibraryLoader::GetModuleHandleW,
    System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, KEY_WOW64_64KEY, REG_BINARY,
        REG_OPTION_NON_VOLATILE, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW,
        RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    },
    System::Threading::{
        CreateMutexW, GetCurrentThread, GetCurrentThreadId, SetThreadPriority,
        THREAD_PRIORITY_ABOVE_NORMAL,
    },
    Graphics::Gdi::{
        BITMAPINFO, BITMAPINFOHEADER, BI_RGB, ClientToScreen, CreateBitmap, CreateDIBSection,
        DIB_RGB_COLORS, DeleteObject, EnumDisplayMonitors, GetDC, GetMonitorInfoW, HDC,
        HGDIOBJ, HMONITOR, MonitorFromPoint, ReleaseDC, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    },
    UI::HiDpi::{
        GetDpiForMonitor, SetProcessDpiAwarenessContext, MDT_EFFECTIVE_DPI,
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    },
    UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON},
    UI::Accessibility::{AccessibleObjectFromWindow, IAccessible},
    UI::WindowsAndMessaging::{
        CallNextHookEx, CreateIconIndirect, DestroyCursor, FindWindowW, GetCursorInfo,
        GetCursorPos, GetForegroundWindow, GetGUIThreadInfo, GetMessageW, GetWindowLongW,
        GetWindowRect, GetWindowThreadProcessId, GWL_EXSTYLE, HCURSOR, ICONINFO, IsIconic,
        LoadCursorW, PeekMessageW, PostMessageW, PostThreadMessageW, CURSORINFO, GUITHREADINFO,
        MSG, OBJID_CARET, OCR_NORMAL, PM_NOREMOVE, IDC_APPSTARTING, IDC_WAIT, SPIF_SENDCHANGE,
        SPI_SETCURSORS, SetSystemCursor, SetWindowsHookExW, SystemParametersInfoW,
        UnhookWindowsHookEx, WM_COMMAND, WM_QUIT, WS_EX_TOOLWINDOW, WH_KEYBOARD_LL, WH_MOUSE_LL,
        WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_XBUTTONDOWN,
        KBDLLHOOKSTRUCT, MSLLHOOKSTRUCT,
    },
};
use windows::core::{Interface, PCWSTR};

pub static LEFT_CLICKS: AtomicI32 = AtomicI32::new(0);
pub static RIGHT_CLICKS: AtomicI32 = AtomicI32::new(0);
pub static OTHER_CLICKS: AtomicI32 = AtomicI32::new(0);
pub static SCROLL: AtomicI32 = AtomicI32::new(0);
pub static KEYS: AtomicI32 = AtomicI32::new(0);
pub static TRACK_KEYS: AtomicBool = AtomicBool::new(false);
pub static VOL_UP: AtomicI32 = AtomicI32::new(0);
pub static VOL_DOWN: AtomicI32 = AtomicI32::new(0);
pub static VOL_MUTE: AtomicI32 = AtomicI32::new(0);
static CURSOR_OVERRIDDEN: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PointerMode {
    Normal,
    Hidden,
    Dot,
}

pub fn desired_pointer_mode(
    enabled: bool,
    hide_pointer: bool,
    show_dot: bool,
    studio_open: bool,
    menu_open: bool,
) -> PointerMode {
    if !enabled || !hide_pointer || studio_open || menu_open {
        PointerMode::Normal
    } else if show_dot {
        PointerMode::Dot
    } else {
        PointerMode::Hidden
    }
}

/// Builds premultiplied BGRA pixel data and a 1-bpp AND mask for a 32x32 cursor.
/// When `dot` is false all pixels are transparent with mask `0xFF`.
/// When `dot` is true draws a 3.5px dark core with a 1.5px white halo centered at `(16, 16)`.
pub fn dot_cursor_pixels(dot: bool) -> ([u8; 32 * 32 * 4], [u8; 32 * 4]) {
    let mut px = [0u8; 32 * 32 * 4];
    let mut mask = [0xFFu8; 32 * 4];
    if !dot {
        return (px, mask);
    }
    for y in 0..32usize {
        for x in 0..32usize {
            let d = (x as f32 + 0.5 - 16.0).hypot(y as f32 + 0.5 - 16.0);
            let outer_a = (5.0 + 0.5 - d).clamp(0.0, 1.0);
            if outer_a <= 0.0 {
                continue;
            }
            let core_a = (3.5 + 0.5 - d).clamp(0.0, 1.0);
            let r = 255.0 * (1.0 - core_a) + 28.0 * core_a;
            let g = 255.0 * (1.0 - core_a) + 28.0 * core_a;
            let b = 255.0 * (1.0 - core_a) + 32.0 * core_a;
            let i = (y * 32 + x) * 4;
            px[i] = (b * outer_a).round() as u8;
            px[i + 1] = (g * outer_a).round() as u8;
            px[i + 2] = (r * outer_a).round() as u8;
            px[i + 3] = (255.0 * outer_a).round() as u8;
            mask[y * 4 + x / 8] &= !(0x80 >> (x & 7));
        }
    }
    (px, mask)
}

pub fn create_dot_cursor(dot: bool) -> Option<HCURSOR> {
    let (px, mask) = dot_cursor_pixels(dot);
    unsafe {
        let bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: 32,
                biHeight: -32,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let hdc = GetDC(None);
        let color = CreateDIBSection(Some(hdc), &bi, DIB_RGB_COLORS, &mut bits, None, 0);
        let _ = ReleaseDC(None, hdc);
        let Ok(color) = color else {
            return None;
        };
        if bits.is_null() {
            let _ = DeleteObject(HGDIOBJ(color.0));
            return None;
        }
        std::ptr::copy_nonoverlapping(px.as_ptr(), bits as *mut u8, px.len());
        let mask_bmp = CreateBitmap(32, 32, 1, 1, Some(mask.as_ptr().cast()));
        if mask_bmp.0.is_null() {
            let _ = DeleteObject(HGDIOBJ(color.0));
            return None;
        }
        let ii = ICONINFO {
            fIcon: false.into(),
            xHotspot: 16,
            yHotspot: 16,
            hbmMask: mask_bmp,
            hbmColor: color,
        };
        let icon = CreateIconIndirect(&ii);
        let _ = DeleteObject(HGDIOBJ(color.0));
        let _ = DeleteObject(HGDIOBJ(mask_bmp.0));
        icon.ok().filter(|h| !h.0.is_null()).map(|h| HCURSOR(h.0))
    }
}

/// Restores Windows default system cursors if this process has overridden `OCR_NORMAL`.
pub fn restore_system_cursors() {
    if !CURSOR_OVERRIDDEN.load(Ordering::Acquire) {
        return;
    }
    let ok = unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_SENDCHANGE).is_ok() };
    if ok {
        CURSOR_OVERRIDDEN.store(false, Ordering::Release);
    }
}

pub struct SystemCursorGuard {
    active: PointerMode,
}

impl SystemCursorGuard {
    pub fn new() -> Self {
        Self { active: PointerMode::Normal }
    }

    pub fn sync(&mut self, mode: PointerMode) {
        if self.active != PointerMode::Normal && !CURSOR_OVERRIDDEN.load(Ordering::Acquire) {
            self.active = PointerMode::Normal;
        }
        if mode == self.active {
            return;
        }
        if mode == PointerMode::Normal {
            self.restore();
            return;
        }
        let Some(hcursor) = create_dot_cursor(mode == PointerMode::Dot) else {
            return;
        };
        // SetSystemCursor takes ownership of hcursor on success; destroy only on failure.
        let ok = unsafe { SetSystemCursor(hcursor, OCR_NORMAL).is_ok() };
        if ok {
            CURSOR_OVERRIDDEN.store(true, Ordering::Release);
            self.active = mode;
        } else {
            unsafe { let _ = DestroyCursor(hcursor); }
        }
    }

    pub fn restore(&mut self) {
        if self.active == PointerMode::Normal && !CURSOR_OVERRIDDEN.load(Ordering::Acquire) {
            return;
        }
        restore_system_cursors();
        if !CURSOR_OVERRIDDEN.load(Ordering::Acquire) {
            self.active = PointerMode::Normal;
        }
    }
}

impl Drop for SystemCursorGuard {
    fn drop(&mut self) {
        if self.active != PointerMode::Normal {
            self.restore();
        }
    }
}

struct ComGuard(bool);
impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize(); }
        }
    }
}

thread_local! {
    static COM_INIT: std::cell::RefCell<Option<ComGuard>> = const { std::cell::RefCell::new(None) };
    static BUSY_CURSORS: Cell<Option<(isize, isize)>> = const { Cell::new(None) };
}

pub fn ensure_com_init() {
    COM_INIT.with(|slot| {
        let mut guard = slot.borrow_mut();
        if guard.is_none() {
            let ok = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() };
            *guard = Some(ComGuard(ok));
        }
    });
}

/// Convert raw Win32 WM_MOUSEWHEEL delta sum into standard scroll notches (120 units = 1 notch).
pub fn scroll_notches(raw_delta: i32) -> f64 {
    raw_delta as f64 / 120.0
}

unsafe extern "system" fn mouse_hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 {
        match w.0 as u32 {
            WM_LBUTTONDOWN => { LEFT_CLICKS.fetch_add(1, Ordering::Relaxed); }
            WM_RBUTTONDOWN => { RIGHT_CLICKS.fetch_add(1, Ordering::Relaxed); }
            WM_MBUTTONDOWN | WM_XBUTTONDOWN => { OTHER_CLICKS.fetch_add(1, Ordering::Relaxed); }
            WM_MOUSEWHEEL => {
                let m = unsafe { &*(l.0 as *const MSLLHOOKSTRUCT) };
                let d = ((m.mouseData >> 16) as i16) as i32;
                if d != 0 {
                    SCROLL.fetch_add(d, Ordering::Relaxed);
                }
            }
            _ => {}
        }
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}

/// Returns true if the virtual-key code represents a typing key (excludes modifiers,
/// function keys, navigation/system keys, and media/browser/volume keys).
pub fn is_typing_key(vk: u32) -> bool {
    !matches!(
        vk,
        0x10..=0x12
            | 0x13
            | 0x14
            | 0x1B
            | 0x21..=0x2E
            | 0x5B..=0x5D
            | 0x70..=0x87
            | 0x90..=0x91
            | 0xA0..=0xA5
            | 0xA6..=0xB7
    )
}

fn typing_key(vk: u32) -> bool {
    if !is_typing_key(vk) {
        return false;
    }
    unsafe {
        let alt = GetAsyncKeyState(0x12) as u16 & 0x8000 != 0;
        let ctrl = GetAsyncKeyState(0x11) as u16 & 0x8000 != 0;
        let win = GetAsyncKeyState(0x5B) as u16 & 0x8000 != 0 || GetAsyncKeyState(0x5C) as u16 & 0x8000 != 0;
        !(alt || ctrl || win)
    }
}

unsafe extern "system" fn key_hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 && matches!(w.0 as u32, 0x100 | 0x104) {
        let k = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
        match k.vkCode {
            0xAF => { VOL_UP.fetch_add(1, Ordering::Relaxed); }
            0xAE => { VOL_DOWN.fetch_add(1, Ordering::Relaxed); }
            0xAD => { VOL_MUTE.fetch_add(1, Ordering::Relaxed); }
            vk if TRACK_KEYS.load(Ordering::Relaxed) && typing_key(vk) => {
                KEYS.fetch_add(1, Ordering::Relaxed);
            }
            _ => {}
        }
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}

/// Runs WH_MOUSE_LL / WH_KEYBOARD_LL on a dedicated message-only thread so render/sleep/audio
/// work on the main thread can never stall Windows input dispatch or trigger hook timeout beeps.
pub struct Hooks {
    tid: u32,
    thread: Option<JoinHandle<()>>,
}
impl Hooks {
    pub fn install() -> Self {
        let (tx, rx) = std::sync::mpsc::sync_channel::<u32>(1);
        let thread = std::thread::Builder::new()
            .name("paw-hooks".into())
            .spawn(move || unsafe {
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
                let mut msg = MSG::default();
                let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
                let hmod = windows::Win32::Foundation::HINSTANCE(module().0);
                let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), Some(hmod), 0).unwrap_or_default();
                let key = SetWindowsHookExW(WH_KEYBOARD_LL, Some(key_hook), Some(hmod), 0).unwrap_or_default();
                let _ = tx.send(GetCurrentThreadId());
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {}
                if !mouse.0.is_null() { let _ = UnhookWindowsHookEx(mouse); }
                if !key.0.is_null() { let _ = UnhookWindowsHookEx(key); }
            })
            .ok();
        let tid = rx.recv().unwrap_or(0);
        Self { tid, thread }
    }
}
impl Drop for Hooks {
    fn drop(&mut self) {
        if self.tid != 0 {
            unsafe { let _ = PostThreadMessageW(self.tid, WM_QUIT, WPARAM(0), LPARAM(0)); }
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

pub fn dpi_aware() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

pub fn dpi_scale(x: i32, y: i32) -> f64 {
    unsafe {
        let mon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut dx = 96u32;
        let mut dy = 96u32;
        if GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy).is_ok() && dx > 0 {
            dx as f64 / 96.0
        } else {
            1.0
        }
    }
}

pub fn cursor_busy() -> bool {
    unsafe {
        let mut info = CURSORINFO {
            cbSize: std::mem::size_of::<CURSORINFO>() as u32,
            ..Default::default()
        };
        if GetCursorInfo(&mut info).is_err() {
            return false;
        }
        let (wait, starting) = BUSY_CURSORS.with(|cell| {
            if let Some(pair) = cell.get() {
                pair
            } else {
                let w = LoadCursorW(None, IDC_WAIT).unwrap_or_default().0 as isize;
                let s = LoadCursorW(None, IDC_APPSTARTING).unwrap_or_default().0 as isize;
                let pair = (w, s);
                cell.set(Some(pair));
                pair
            }
        });
        let cur = info.hCursor.0 as isize;
        cur != 0 && (cur == wait || cur == starting)
    }
}

pub fn foreground() -> HWND {
    unsafe { GetForegroundWindow() }
}

pub fn iconic(hwnd: HWND) -> bool {
    unsafe { IsIconic(hwnd).as_bool() }
}

pub fn is_tool_window(hwnd: HWND) -> bool {
    unsafe { (GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0) != 0 }
}

pub fn caret_fits(kx: i32, ky: i32, kw: i32, kh: i32, fg: windows::Win32::Foundation::RECT) -> bool {
    if kh < 6 || !(1..=64).contains(&kw) { return false; }
    let work = work_area(kx, ky);
    if kx + kw < work.left || ky + kh < work.top || kx > work.right || ky > work.bottom { return false; }
    kx + kw >= fg.left - 32 && kx <= fg.right + 32 && ky + kh >= fg.top - 32 && ky <= fg.bottom + 32
}

pub fn rect_overlaps(ax: i32, ay: i32, aw: i32, ah: i32, b: windows::Win32::Foundation::RECT) -> bool {
    ax < b.right && ax + aw > b.left && ay < b.bottom && ay + ah > b.top
}

pub fn rect_blocks_caret(rx: i32, ry: i32, w: i32, h: i32, caret: (i32, i32, i32, i32)) -> bool {
    let (kx, ky, kw, kh) = caret;
    rect_overlaps(rx, ry, w, h, windows::Win32::Foundation::RECT { left: kx, top: ky, right: kx + kw, bottom: ky + kh })
}

pub fn has_outside_side(rc: windows::Win32::Foundation::RECT, work: windows::Win32::Foundation::RECT, w: i32, h: i32) -> bool {
    (rc.left - w >= work.left && rc.left <= work.right)
        || (rc.right >= work.left && rc.right + w <= work.right)
        || (rc.top - h >= work.top && rc.top <= work.bottom)
        || (rc.bottom >= work.top && rc.bottom + h <= work.bottom)
}

#[allow(clippy::too_many_arguments)]
pub fn need_aside_move(
    aside: Option<(i32, i32)>,
    aside_fg: isize,
    cur_fg: isize,
    rc: windows::Win32::Foundation::RECT,
    work: windows::Win32::Foundation::RECT,
    w: i32,
    h: i32,
    caret: Option<(i32, i32, i32, i32)>,
) -> bool {
    match aside {
        None => true,
        Some((rx, ry)) => {
            cur_fg != aside_fg
                || caret.is_some_and(|c| rect_blocks_caret(rx, ry, w, h, c))
                || (rect_overlaps(rx, ry, w, h, rc) && has_outside_side(rc, work, w, h))
        }
    }
}

pub fn aside_spot(
    rc: windows::Win32::Foundation::RECT,
    work: windows::Win32::Foundation::RECT,
    w: i32,
    h: i32,
    cat_x: i32,
    cat_y: i32,
    caret: Option<(i32, i32, i32, i32)>,
) -> (i32, i32) {
    let max_x = (work.right - w).max(work.left);
    let max_y = (work.bottom - h).max(work.top);
    let ref_x = (cat_x - w / 2).clamp(rc.left, (rc.right - w).max(rc.left)).clamp(work.left, max_x);
    let ref_y = (cat_y - h / 2).clamp(rc.top, (rc.bottom - h).max(rc.top)).clamp(work.top, max_y);
    let clear = |x: i32, y: i32| caret.is_none_or(|c| !rect_blocks_caret(x, y, w, h, c));
    let dist2 = |ax: i32, ay: i32, bx: i32, by: i32| -> i64 {
        let dx = (ax - bx) as i64;
        let dy = (ay - by) as i64;
        dx * dx + dy * dy
    };

    let mut sides = Vec::with_capacity(4);
    if rc.left - w >= work.left && rc.left <= work.right { sides.push((rc.left - w, ref_y)); }
    if rc.right >= work.left && rc.right + w <= work.right { sides.push((rc.right, ref_y)); }
    if rc.top - h >= work.top && rc.top <= work.bottom { sides.push((ref_x, rc.top - h)); }
    if rc.bottom >= work.top && rc.bottom + h <= work.bottom { sides.push((ref_x, rc.bottom)); }
    if let Some(&best) = sides
        .iter()
        .filter(|&&(x, y)| clear(x, y))
        .min_by_key(|&&(x, y)| dist2(x + w / 2, y + h / 2, cat_x, cat_y))
    {
        return best;
    }

    let (ax, ay) = caret.map_or((cat_x, cat_y), |(kx, ky, kw, kh)| (kx + kw / 2, ky + kh / 2));
    let corners = [(work.left, work.top), (max_x, work.top), (work.left, max_y), (max_x, max_y)];
    corners
        .into_iter()
        .filter(|&(x, y)| clear(x, y))
        .max_by_key(|&(x, y)| (!rect_overlaps(x, y, w, h, rc), dist2(x + w / 2, y + h / 2, ax, ay)))
        .unwrap_or((max_x, max_y))
}

pub fn beside_caret(kx: i32, ky: i32, kw: i32, kh: i32, w: i32, h: i32, work: windows::Win32::Foundation::RECT) -> (i32, i32) {
    let gap = 28;
    let right = kx + kw + gap;
    let left = kx - gap - w;
    let below = ky + kh + gap;
    let above = ky - gap - h;
    let mid_y = ky + kh / 2 - h / 2;
    let mid_x = kx + kw / 2 - w / 2;
    let (mut x, mut y) = if right + w <= work.right {
        (right, mid_y)
    } else if left >= work.left {
        (left, mid_y)
    } else if below + h <= work.bottom {
        (mid_x, below)
    } else {
        (mid_x, above)
    };
    x = x.clamp(work.left, (work.right - w).max(work.left));
    y = y.clamp(work.top, (work.bottom - h).max(work.top));
    (x, y)
}

pub fn caret_rect() -> Option<(i32, i32, i32, i32)> {
    ensure_com_init();
    unsafe {
        let fg = GetForegroundWindow();
        let rc = window_rect(fg)?;
        let tid = GetWindowThreadProcessId(fg, None);
        let mut gui = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        let _ = GetGUIThreadInfo(tid, &mut gui);
        if !gui.hwndCaret.0.is_null() {
            let mut pt = POINT { x: gui.rcCaret.left, y: gui.rcCaret.top };
            if ClientToScreen(gui.hwndCaret, &mut pt).as_bool() {
                let w = (gui.rcCaret.right - gui.rcCaret.left).max(1);
                let h = gui.rcCaret.bottom - gui.rcCaret.top;
                if caret_fits(pt.x, pt.y, w, h, rc) { return Some((pt.x, pt.y, w, h)); }
            }
        }
        let hwnd = if !gui.hwndFocus.0.is_null() { gui.hwndFocus } else { fg };
        msaa_caret(hwnd, rc).or_else(|| msaa_caret(fg, rc))
    }
}

fn msaa_caret(hwnd: HWND, fg: windows::Win32::Foundation::RECT) -> Option<(i32, i32, i32, i32)> {
    unsafe {
        if hwnd.0.is_null() { return None; }
        let mut raw = std::ptr::null_mut();
        AccessibleObjectFromWindow(hwnd, OBJID_CARET.0 as u32, &IAccessible::IID, &mut raw).ok()?;
        if raw.is_null() { return None; }
        let acc = IAccessible::from_raw(raw);
        let mut x = 0;
        let mut y = 0;
        let mut w = 0;
        let mut h = 0;
        let child = windows::Win32::System::Variant::VARIANT::from(0i32);
        acc.accLocation(&mut x, &mut y, &mut w, &mut h, &child).ok()?;
        let w = w.max(1);
        if caret_fits(x, y, w, h, fg) { Some((x, y, w, h)) } else { None }
    }
}

pub fn window_rect(hwnd: HWND) -> Option<windows::Win32::Foundation::RECT> {
    unsafe {
        let mut rc = windows::Win32::Foundation::RECT::default();
        if hwnd.0.is_null() || GetWindowRect(hwnd, &mut rc).is_err() { None } else { Some(rc) }
    }
}

pub fn work_area(x: i32, y: i32) -> RECT {
    unsafe {
        let mon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(mon, &mut info).as_bool() { info.rcWork } else { RECT { left: 0, top: 0, right: 1920, bottom: 1080 } }
    }
}

unsafe extern "system" fn enum_monitor_cb(
    _mon: HMONITOR,
    _hdc: HDC,
    rc: *mut RECT,
    lp: LPARAM,
) -> windows::core::BOOL {
    if !rc.is_null() && lp.0 != 0 {
        unsafe {
            let rects = &mut *(lp.0 as *mut Vec<RECT>);
            let r = *rc;
            if r.right > r.left && r.bottom > r.top {
                rects.push(r);
            }
        }
    }
    true.into()
}

/// Enumerates all display monitor rectangles in virtual-screen coordinates, falling back to `work_area(0, 0)`.
pub fn monitor_rects() -> Vec<RECT> {
    let mut rects: Vec<RECT> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(enum_monitor_cb),
            LPARAM((&mut rects as *mut Vec<RECT>) as isize),
        );
    }
    if rects.is_empty() {
        rects.push(work_area(0, 0));
    }
    rects
}

pub fn cursor_pos() -> (i32, i32) {
    unsafe {
        let mut p = POINT::default();
        if GetCursorPos(&mut p).is_ok() { (p.x, p.y) } else { (0, 0) }
    }
}

pub fn buttons() -> (bool, bool, bool) {
    unsafe {
        (
            GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000 != 0,
            GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000 != 0,
            GetAsyncKeyState(VK_MBUTTON.0 as i32) as u16 & 0x8000 != 0,
        )
    }
}

pub fn take_counts() -> (i32, i32, i32, i32, i32) {
    (
        LEFT_CLICKS.swap(0, Ordering::Relaxed),
        RIGHT_CLICKS.swap(0, Ordering::Relaxed),
        OTHER_CLICKS.swap(0, Ordering::Relaxed),
        SCROLL.swap(0, Ordering::Relaxed),
        KEYS.swap(0, Ordering::Relaxed),
    )
}

/// Drains and returns `(vol_up, vol_down, vol_mute)` key-down counts captured by the keyboard hook.
pub fn take_volume_keys() -> (i32, i32, i32) {
    (
        VOL_UP.swap(0, Ordering::Relaxed),
        VOL_DOWN.swap(0, Ordering::Relaxed),
        VOL_MUTE.swap(0, Ordering::Relaxed),
    )
}

/// Maps a WASAPI `(level, muted)` transition to a meow loudness cue (`1.0` loud, `0.0` soft),
/// suppressing duplicate events within 350ms of a hardware volume key press.
pub fn wasapi_volume_event(
    since_key: std::time::Duration,
    prev: (f32, bool),
    cur: (f32, bool),
) -> Option<f32> {
    if since_key <= std::time::Duration::from_millis(350) {
        return None;
    }
    let (pv, pm) = prev;
    let (nv, nm) = cur;
    if (nv - pv).abs() <= 0.005 && nm == pm {
        return None;
    }
    Some(if nv > pv + 0.005 && !nm { 1.0 } else { 0.0 })
}

struct VolumeCache {
    enumerator: IMMDeviceEnumerator,
    endpoint: Option<(String, IAudioEndpointVolume)>,
}

thread_local! {
    static VOL_CACHE: std::cell::RefCell<Option<VolumeCache>> = const { std::cell::RefCell::new(None) };
}

fn device_id_string(device: &IMMDevice) -> Option<String> {
    unsafe {
        let raw = device.GetId().ok()?;
        let s = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0.cast()));
        s
    }
}

/// Returns `(scalar_0_to_1, muted)` from the current default `eRender`/`eConsole` audio endpoint,
/// refreshing the cached endpoint whenever the default device ID changes.
pub fn volume_state() -> Option<(f32, bool)> {
    ensure_com_init();
    VOL_CACHE.with(|slot| {
        let mut guard = slot.borrow_mut();
        if guard.is_none() {
            let enumerator: IMMDeviceEnumerator =
                unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()?;
            *guard = Some(VolumeCache { enumerator, endpoint: None });
        }
        let cache = guard.as_mut()?;
        let Ok(device) = (unsafe { cache.enumerator.GetDefaultAudioEndpoint(eRender, eConsole) }) else {
            *guard = None;
            return None;
        };
        let id = device_id_string(&device)?;
        let need_activate = cache.endpoint.as_ref().is_none_or(|(cached_id, _)| cached_id != &id);
        if need_activate {
            cache.endpoint = None;
            let vol: IAudioEndpointVolume =
                unsafe { device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) }.ok()?;
            cache.endpoint = Some((id, vol));
        }
        let ep = &cache.endpoint.as_ref()?.1;
        let Ok(scalar) = (unsafe { ep.GetMasterVolumeLevelScalar() }) else {
            cache.endpoint = None;
            return None;
        };
        let Ok(muted) = (unsafe { ep.GetMute() }) else {
            cache.endpoint = None;
            return None;
        };
        Some((scalar, muted.as_bool()))
    })
}

pub fn volume_level() -> Option<f32> {
    volume_state().map(|(v, _)| v)
}

pub fn parse_run_path(raw: &str) -> &str {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix('"') {
        rest.split('"').next().unwrap_or("").trim()
    } else {
        s
    }
}

pub fn startup_approved_enabled(bytes: &[u8]) -> bool {
    bytes.first().is_none_or(|b| (b & 1) == 0)
}

pub fn autostart_on() -> bool {
    unsafe {
        let mut key = HKEY::default();
        let err = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(windows::core::w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run").as_ptr()),
            None,
            KEY_QUERY_VALUE | KEY_WOW64_64KEY,
            &mut key,
        );
        if err.0 != 0 { return false; }
        let mut kind = REG_VALUE_TYPE(0);
        let mut size = 0u32;
        let q = RegQueryValueExW(key, PCWSTR(windows::core::w!("PawCursor").as_ptr()), None, Some(&mut kind), None, Some(&mut size));
        if q.0 != 0 || size < 2 || kind != REG_SZ {
            let _ = RegCloseKey(key);
            return false;
        }
        let mut buf = vec![0u16; (size as usize).div_ceil(2)];
        let mut bytes_len = (buf.len() * 2) as u32;
        let ok = RegQueryValueExW(
            key,
            PCWSTR(windows::core::w!("PawCursor").as_ptr()),
            None,
            Some(&mut kind),
            Some(buf.as_mut_ptr() as *mut u8),
            Some(&mut bytes_len),
        ).0 == 0;
        let _ = RegCloseKey(key);
        if !ok { return false; }
        let nul = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let raw = String::from_utf16_lossy(&buf[..nul]);
        let exe_path = parse_run_path(&raw);
        if exe_path.is_empty() || !std::path::Path::new(exe_path).is_file() {
            return false;
        }
        // Also respect Windows Task Manager StartupApproved disabled state.
        let mut akey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(windows::core::w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run").as_ptr()),
            None,
            KEY_QUERY_VALUE | KEY_WOW64_64KEY,
            &mut akey,
        ).0 == 0 {
            let mut akind = REG_VALUE_TYPE(0);
            let mut abuf = [0u8; 16];
            let mut alen = abuf.len() as u32;
            let got = RegQueryValueExW(
                akey,
                PCWSTR(windows::core::w!("PawCursor").as_ptr()),
                None,
                Some(&mut akind),
                Some(abuf.as_mut_ptr()),
                Some(&mut alen),
            ).0 == 0;
            let _ = RegCloseKey(akey);
            if got && akind == REG_BINARY && alen > 0 && !startup_approved_enabled(&abuf[..alen as usize]) {
                return false;
            }
        }
        true
    }
}

pub fn set_autostart(on: bool) {
    unsafe {
        let mut key = HKEY::default();
        let err = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(windows::core::w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run").as_ptr()),
            None,
            PCWSTR::default(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE | KEY_WOW64_64KEY,
            None,
            &mut key,
            None,
        );
        if err.0 != 0 { return; }
        if on {
            if let Ok(exe) = std::env::current_exe() {
                let quoted = format!("\"{}\"", exe.display());
                let mut v: Vec<u16> = OsStr::new(&quoted).encode_wide().collect();
                v.push(0);
                let _ = RegSetValueExW(
                    key,
                    PCWSTR(windows::core::w!("PawCursor").as_ptr()),
                    None,
                    REG_SZ,
                    Some(std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 2)),
                );
            }
            // Clear any disabled override in StartupApproved\Run so Windows launches PawCursor on login.
            let mut akey = HKEY::default();
            if RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(windows::core::w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run").as_ptr()),
                None,
                KEY_SET_VALUE | KEY_WOW64_64KEY,
                &mut akey,
            ).0 == 0 {
                let _ = RegDeleteValueW(akey, PCWSTR(windows::core::w!("PawCursor").as_ptr()));
                let _ = RegCloseKey(akey);
            }
        } else {
            let _ = RegDeleteValueW(key, PCWSTR(windows::core::w!("PawCursor").as_ptr()));
        }
        let _ = RegCloseKey(key);
    }
}

pub struct InstanceGuard(HANDLE);
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            unsafe { let _ = CloseHandle(self.0); }
        }
    }
}

/// Acquire a per-session named mutex to prevent duplicate PawCursor instances.
/// If another instance is already running, notifies it to open Studio and returns `None`.
pub fn acquire_single_instance() -> Option<InstanceGuard> {
    unsafe {
        let Ok(handle) = CreateMutexW(None, false, windows::core::w!("Local\\PawCursor_SingleInstance_Mutex")) else {
            return Some(InstanceGuard(HANDLE::default()));
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(handle);
            if let Ok(existing) = FindWindowW(windows::core::w!("PawCursorOverlay"), PCWSTR::default())
                && !existing.0.is_null()
            {
                let _ = PostMessageW(Some(existing), WM_COMMAND, WPARAM(crate::overlay::ID_STUDIO as usize), LPARAM(0));
            }
            return None;
        }
        Some(InstanceGuard(handle))
    }
}

pub fn module() -> HMODULE {
    unsafe { GetModuleHandleW(None).unwrap_or_default() }
}

/// Hint the OS to reclaim unused working-set pages (e.g. one-time shader compiler or closed Studio memory).
pub fn trim_working_set() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn SetProcessWorkingSetSize(h_process: isize, min: usize, max: usize) -> i32;
    }
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}
