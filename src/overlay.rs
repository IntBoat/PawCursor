use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering};
use windows::Win32::{
    Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM},
    Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
        CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateBitmap, CreateCompatibleDC, CreateDIBSection,
        CreateFontW, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, DT_CALCRECT, DT_CENTER,
        DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, FF_DONTCARE, FW_SEMIBOLD,
        GdiFlush, GetDC, HBITMAP, HBRUSH, HDC, HGDIOBJ, OUT_DEFAULT_PRECIS, ReleaseDC,
        SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
    },
    UI::Input::KeyboardAndMouse::{MOD_ALT, MOD_CONTROL, MOD_WIN, RegisterHotKey, UnregisterHotKey},
    UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW},
    UI::WindowsAndMessaging::*,
};
use windows::core::{PCWSTR, w};

pub const WM_APP_TOGGLE: u32 = WM_APP + 1;
pub const WM_TRAY: u32 = WM_APP + 2;
const TIMER_MODAL: usize = 1;
pub static MENU_HIT: AtomicI32 = AtomicI32::new(0);
pub static MENU_OPEN: AtomicBool = AtomicBool::new(false);
pub static TRAY_LANG: AtomicI32 = AtomicI32::new(0);
pub static TRAY_ENABLED: AtomicBool = AtomicBool::new(true);
static OVERLAY_HWND: AtomicIsize = AtomicIsize::new(0);

thread_local! {
    static FRAME_TICK: Cell<Option<fn()>> = const { Cell::new(None) };
    static IN_TICK: Cell<bool> = const { Cell::new(false) };
}

pub fn set_frame_tick(cb: Option<fn()>) {
    FRAME_TICK.with(|c| c.set(cb));
}

pub fn set_modal_timer(on: bool) {
    let raw = OVERLAY_HWND.load(Ordering::Relaxed);
    if raw == 0 { return; }
    let hwnd = HWND(raw as *mut _);
    unsafe {
        if on {
            let _ = SetTimer(Some(hwnd), TIMER_MODAL, 16, None);
        } else {
            let _ = KillTimer(Some(hwnd), TIMER_MODAL);
        }
    }
}

fn run_frame_tick() {
    IN_TICK.with(|busy| {
        if busy.get() { return; }
        busy.set(true);
        if let Some(cb) = FRAME_TICK.with(|c| c.get()) {
            cb();
        }
        busy.set(false);
    });
}

pub const ID_TOGGLE: i32 = 1;
pub const ID_STUDIO: i32 = 2;
pub const ID_AUTOSTART: i32 = 3;
pub const ID_QUIT: i32 = 4;
pub const ID_YARN: i32 = 5;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn format_meow_word(base: &str, loud: f32) -> String {
    let trimmed = base.trim().trim_end_matches(['!', '！']).trim_end();
    let core = if trimmed.is_empty() { "MEOW" } else { trimmed };
    if loud > 0.5 {
        format!("{core}!")
    } else {
        core.to_string()
    }
}

pub fn clamp_bubble_pos(x: i32, y: i32, w: i32, h: i32, work: RECT) -> (i32, i32) {
    let min_x = work.left + 4;
    let max_x = (work.right - w - 4).max(min_x);
    let min_y = work.top + 4;
    let max_y = (work.bottom - h - 4).max(min_y);
    (x.clamp(min_x, max_x), y.clamp(min_y, max_y))
}

/// Synthesize a crisp 32x32 rounded sky-blue PawCursor icon in memory (zero external `.ico` file).
pub fn app_icon() -> HICON {
    const S: i32 = 32;
    unsafe {
        let bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: S,
                biHeight: -S,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let hdc = GetDC(None);
        let Ok(color) = CreateDIBSection(Some(hdc), &bi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = ReleaseDC(None, hdc);
            return LoadIconW(None, IDI_APPLICATION).unwrap_or_default();
        };
        let _ = ReleaseDC(None, hdc);
        let dst = std::slice::from_raw_parts_mut(bits as *mut u8, (S * S * 4) as usize);
        let toes = [(9.0f32, 13.0f32, 2.7f32), (13.6, 9.6, 2.8), (18.4, 9.6, 2.8), (23.0, 13.0, 2.7)];
        for y in 0..S {
            for x in 0..S {
                let fx = x as f32 + 0.5;
                let fy = y as f32 + 0.5;
                // Rounded square badge SDF
                let qx = (fx - 16.0).abs() - 9.0;
                let qy = (fy - 16.0).abs() - 9.0;
                let d_bg = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - 6.0;
                let a_bg = (0.5 - d_bg).clamp(0.0, 1.0);
                // Main paw pad (soft oval) + 4 toe beans
                let mut d_paw = ((fx - 16.0) / 5.4).hypot((fy - 20.0) / 4.4) * 4.4 - 4.4;
                for (tx, ty, tr) in toes {
                    d_paw = d_paw.min((fx - tx).hypot(fy - ty) - tr);
                }
                let a_paw = (0.5 - d_paw).clamp(0.0, 1.0);
                let t = fy / S as f32;
                let r = (43.0 * (1.0 - t) + 32.0 * t) * (1.0 - a_paw) + 255.0 * a_paw;
                let g = (154.0 * (1.0 - t) + 122.0 * t) * (1.0 - a_paw) + 255.0 * a_paw;
                let b = (238.0 * (1.0 - t) + 220.0 * t) * (1.0 - a_paw) + 255.0 * a_paw;
                let i = ((y * S + x) * 4) as usize;
                dst[i] = (b * a_bg).round() as u8;
                dst[i + 1] = (g * a_bg).round() as u8;
                dst[i + 2] = (r * a_bg).round() as u8;
                dst[i + 3] = (255.0 * a_bg).round() as u8;
            }
        }
        let mask = CreateBitmap(S, S, 1, 1, None);
        let ii = ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&ii).unwrap_or_default();
        let _ = DeleteObject(HGDIOBJ(color.0));
        let _ = DeleteObject(HGDIOBJ(mask.0));
        icon
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_HOTKEY => {
                let _ = PostMessageW(Some(hwnd), WM_APP_TOGGLE, WPARAM(0), LPARAM(0));
                LRESULT(0)
            }
            WM_COMMAND => {
                let id = (w.0 & 0xffff) as i32;
                if (ID_TOGGLE..=ID_YARN).contains(&id) {
                    MENU_HIT.store(id, Ordering::Relaxed);
                }
                LRESULT(0)
            }
            WM_TIMER => {
                if w.0 == TIMER_MODAL {
                    run_frame_tick();
                }
                LRESULT(0)
            }
            WM_TRAY => {
                if l.0 as u32 == WM_RBUTTONUP || l.0 as u32 == WM_LBUTTONUP {
                    let menu = CreatePopupMenu().unwrap_or_default();
                    let lang = crate::i18n::Lang::ALL
                        .get(TRAY_LANG.load(Ordering::Relaxed) as usize)
                        .copied()
                        .unwrap_or(crate::i18n::Lang::En);
                    let t = crate::i18n::tr(lang);
                    let en_flag = if TRAY_ENABLED.load(Ordering::Relaxed) { MF_STRING | MF_CHECKED } else { MF_STRING };
                    let _ = AppendMenuW(menu, en_flag, ID_TOGGLE as usize, PCWSTR(wide(t.enable).as_ptr()));
                    let yarn = if crate::yarn::YARN_PRESENT.load(Ordering::Relaxed) { t.yarn_in } else { t.yarn_out };
                    let _ = AppendMenuW(menu, MF_STRING, ID_YARN as usize, PCWSTR(wide(yarn).as_ptr()));
                    let _ = AppendMenuW(menu, MF_STRING, ID_STUDIO as usize, PCWSTR(wide(t.customize).as_ptr()));
                    let auto_flag = if crate::platform::autostart_on() { MF_STRING | MF_CHECKED } else { MF_STRING };
                    let _ = AppendMenuW(menu, auto_flag, ID_AUTOSTART as usize, PCWSTR(wide(t.autostart).as_ptr()));
                    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::default());
                    let _ = AppendMenuW(menu, MF_STRING, ID_QUIT as usize, PCWSTR(wide(t.quit).as_ptr()));
                    let _ = SetForegroundWindow(hwnd);
                    let mut pt = POINT::default();
                    let _ = GetCursorPos(&mut pt);
                    MENU_OPEN.store(true, Ordering::Relaxed);
                    crate::platform::restore_system_cursors();
                    let _ = SetTimer(Some(hwnd), TIMER_MODAL, 16, None);
                    let _ = TrackPopupMenu(menu, TPM_RIGHTALIGN, pt.x, pt.y, None, hwnd, None);
                    let _ = KillTimer(Some(hwnd), TIMER_MODAL);
                    MENU_OPEN.store(false, Ordering::Relaxed);
                    let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
                    let _ = DestroyMenu(menu);
                }
                LRESULT(0)
            }
            WM_QUERYENDSESSION => {
                crate::platform::restore_system_cursors();
                DefWindowProcW(hwnd, msg, w, l)
            }
            WM_ENDSESSION => {
                if w.0 != 0 {
                    crate::platform::restore_system_cursors();
                }
                DefWindowProcW(hwnd, msg, w, l)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}

struct BubbleCache {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    w: i32,
    h: i32,
    key: (String, i32),
}

impl Drop for BubbleCache {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(HGDIOBJ(self.bmp.0));
            let _ = DeleteDC(self.dc);
        }
    }
}

pub struct Overlay {
    pub hwnd: HWND,
    pub bubble: HWND,
    icon: HICON,
    visible: Cell<bool>,
    bubble_visible: Cell<bool>,
    bubble_cache: Option<BubbleCache>,
}

impl Overlay {
    pub fn new() -> Self {
        unsafe {
            let hinst = HINSTANCE(crate::platform::module().0);
            let cls = w!("PawCursorOverlay");
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(proc),
                hInstance: hinst,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                hbrBackground: HBRUSH::default(),
                lpszClassName: PCWSTR(cls.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassExW(&wc);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                PCWSTR(cls.as_ptr()),
                PCWSTR(w!("PawCursor").as_ptr()),
                WS_POPUP,
                0, 0, 240, 220,
                None, None, Some(hinst), None,
            ).unwrap_or_default();
            let _ = ShowWindow(hwnd, SW_HIDE);

            let bcls = w!("PawCursorBubble");
            let _ = RegisterClassExW(&WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(proc),
                hInstance: hinst,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: PCWSTR(bcls.as_ptr()),
                ..Default::default()
            });
            let bubble = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                PCWSTR(bcls.as_ptr()),
                PCWSTR::default(),
                WS_POPUP,
                0, 0, 160, 48,
                None, None, Some(hinst), None,
            ).unwrap_or_default();
            let _ = ShowWindow(bubble, SW_HIDE);

            let icon = app_icon();
            let mut nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: 1,
                uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                uCallbackMessage: WM_TRAY,
                hIcon: icon,
                ..Default::default()
            };
            let tip = wide("PawCursor");
            nid.szTip[..tip.len().min(127)].copy_from_slice(&tip[..tip.len().min(127)]);
            let _ = Shell_NotifyIconW(NIM_ADD, &nid);

            OVERLAY_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
            let _ = RegisterHotKey(Some(hwnd), 1, MOD_CONTROL | MOD_ALT | MOD_WIN, 0x43);
            Self {
                hwnd,
                bubble,
                icon,
                visible: Cell::new(false),
                bubble_visible: Cell::new(false),
                bubble_cache: None,
            }
        }
    }

    pub fn show(&self, on: bool) {
        if self.visible.replace(on) != on {
            unsafe { let _ = ShowWindow(self.hwnd, if on { SW_SHOWNA } else { SW_HIDE }); }
        }
    }

    pub fn update_bubble(&mut self, text: &str, cx: i32, top_y: i32, scale: f32, alpha: f32) {
        let scale = scale.clamp(0.4, 4.0);
        let scaled_h = (44.0 * scale).round().max(24.0) as i32;
        let needs_rebuild = self
            .bubble_cache
            .as_ref()
            .is_none_or(|c| c.key.0 != text || c.key.1 != scaled_h);
        unsafe {
            if needs_rebuild {
                let screen = GetDC(None);
                let mem = CreateCompatibleDC(Some(screen));
                let _ = ReleaseDC(None, screen);
                if mem.0.is_null() {
                    return;
                }
                let font_h = ((18.0 * scale).round() as i32).max(10);
                let face = wide("Segoe UI");
                let font = CreateFontW(
                    font_h, 0, 0, 0, FW_SEMIBOLD.0 as i32, 0, 0, 0, DEFAULT_CHARSET,
                    OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY,
                    (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32, PCWSTR(face.as_ptr()),
                );
                let old_font = if !font.0.is_null() { Some(SelectObject(mem, HGDIOBJ(font.0))) } else { None };
                let mut wtext = wide(text);
                let mut calc = RECT::default();
                let _ = DrawTextW(mem, &mut wtext, &mut calc, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
                let text_w = (calc.right - calc.left).max(0);
                let w = ((120.0 * scale).round() as i32).max(text_w + (36.0 * scale).round() as i32);
                let h = scaled_h;
                let bi = BITMAPINFO {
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
                let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
                let Ok(bmp) = CreateDIBSection(Some(mem), &bi, DIB_RGB_COLORS, &mut bits, None, 0) else {
                    if let Some(prev) = old_font { SelectObject(mem, prev); }
                    if !font.0.is_null() { let _ = DeleteObject(HGDIOBJ(font.0)); }
                    let _ = DeleteDC(mem);
                    return;
                };
                let old_bmp = SelectObject(mem, HGDIOBJ(bmp.0));
                if !bits.is_null() {
                    let px = std::slice::from_raw_parts_mut(bits as *mut u8, (w * h * 4) as usize);
                    px.fill(0xFF);
                    let _ = SetBkMode(mem, TRANSPARENT);
                    let _ = SetTextColor(mem, COLORREF(0x003B291E));
                    let pad_x = (8.0 * scale).round() as i32;
                    let pad_y = (4.0 * scale).round() as i32;
                    let mut rect = RECT { left: pad_x, top: pad_y, right: w - pad_x, bottom: h - pad_y };
                    let _ = DrawTextW(mem, &mut wtext, &mut rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                    let _ = GdiFlush();

                    // Apply rounded-pill alpha mask & subtle warm border (GDI zeros alpha on text pixels).
                    let hw = w as f32 * 0.5 - 2.0 * scale;
                    let hh = h as f32 * 0.5 - 2.0 * scale;
                    let rad = (14.0 * scale).min(hw.min(hh)).max(2.0);
                    let border_w = (1.5 * scale).max(1.0);
                    for py in 0..h {
                        for px_i in 0..w {
                            let qx = (px_i as f32 + 0.5 - w as f32 * 0.5).abs() - (hw - rad);
                            let qy = (py as f32 + 0.5 - h as f32 * 0.5).abs() - (hh - rad);
                            let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rad;
                            let a_bg = (0.5 - d).clamp(0.0, 1.0) * 0.96;
                            let idx = ((py * w + px_i) * 4) as usize;
                            if a_bg <= 0.001 {
                                px[idx..idx + 4].fill(0);
                            } else {
                                let border = ((d + border_w) / border_w).clamp(0.0, 1.0);
                                let b = px[idx] as f32 * (1.0 - border) + 217.0 * border;
                                let g = px[idx + 1] as f32 * (1.0 - border) + 225.0 * border;
                                let r = px[idx + 2] as f32 * (1.0 - border) + 234.0 * border;
                                px[idx] = (b * a_bg).round() as u8;
                                px[idx + 1] = (g * a_bg).round() as u8;
                                px[idx + 2] = (r * a_bg).round() as u8;
                                px[idx + 3] = (255.0 * a_bg).round() as u8;
                            }
                        }
                    }
                }
                if let Some(prev) = old_font { SelectObject(mem, prev); }
                if !font.0.is_null() { let _ = DeleteObject(HGDIOBJ(font.0)); }
                self.bubble_cache = Some(BubbleCache {
                    dc: mem,
                    bmp,
                    old: old_bmp,
                    w,
                    h,
                    key: (text.to_string(), scaled_h),
                });
            }
            let Some(cache) = self.bubble_cache.as_ref() else { return; };
            let work = crate::platform::work_area(cx, top_y);
            let (x, y) = clamp_bubble_pos(cx - cache.w / 2, top_y - cache.h, cache.w, cache.h, work);
            let dst = POINT { x, y };
            let size = SIZE { cx: cache.w, cy: cache.h };
            let src = POINT { x: 0, y: 0 };
            let bf = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
                AlphaFormat: AC_SRC_ALPHA as u8,
                BlendFlags: 0,
            };
            let _ = UpdateLayeredWindow(
                self.bubble, None, Some(&dst), Some(&size), Some(cache.dc), Some(&src),
                COLORREF(0), Some(&bf), ULW_ALPHA,
            );
            if !self.bubble_visible.replace(true) {
                let _ = ShowWindow(self.bubble, SW_SHOWNA);
            }
        }
    }

    pub fn hide_bubble(&self) {
        if self.bubble_visible.replace(false) {
            unsafe { let _ = ShowWindow(self.bubble, SW_HIDE); }
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            let nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.hwnd,
                uID: 1,
                ..Default::default()
            };
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            if !self.icon.0.is_null() { let _ = DestroyIcon(self.icon); }
            let _ = UnregisterHotKey(Some(self.hwnd), 1);
            let _ = DestroyWindow(self.hwnd);
            let _ = DestroyWindow(self.bubble);
        }
    }
}
