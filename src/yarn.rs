use crate::model::rand_f64;
use crate::overlay::wide;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::{
    Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, WPARAM},
    Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
        CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC,
        HGDIOBJ, ReleaseDC, SelectObject,
    },
    UI::WindowsAndMessaging::*,
};
use windows::core::{PCWSTR, w};

pub static YARN_PRESENT: AtomicBool = AtomicBool::new(false);
static YARN_GONE: AtomicBool = AtomicBool::new(false);
static YARN_CLICKED: AtomicBool = AtomicBool::new(false);

const BALL_SIZE: i32 = 52;
const BALL_HALF: i32 = BALL_SIZE / 2;
const BALL_R: f64 = 20.0;

pub struct Yarn {
    hwnd: HWND,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    last_xy: (i32, i32),
    grabbed: bool,
    present: bool,
}

impl Yarn {
    pub fn new() -> Self {
        Self {
            hwnd: HWND::default(),
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            last_xy: (i32::MIN, i32::MIN),
            grabbed: false,
            present: false,
        }
    }

    pub fn present(&self) -> bool {
        self.present
    }

    pub fn grabbed(&self) -> bool {
        self.grabbed
    }

    pub fn pos(&self) -> (f64, f64) {
        (self.x, self.y)
    }

    pub fn spawn_headless(&mut self, x: f64, y: f64, vx: f64, vy: f64) {
        self.x = x;
        self.y = y;
        self.vx = vx;
        self.vy = vy;
        self.grabbed = false;
        self.present = true;
    }

    pub fn toggle(&mut self) {
        if self.present { self.remove(); } else { self.toss(); }
    }

    pub fn toss(&mut self) {
        let mut p = POINT::default();
        unsafe { let _ = GetCursorPos(&mut p); }
        let work = crate::platform::work_area(p.x, p.y);
        let pad = 64;
        let x0 = p.x.clamp(work.left + pad, (work.right - pad).max(work.left + pad));
        let y0 = p.y.clamp(work.top + pad, (work.bottom - pad).max(work.top + pad));
        let cx = (work.left + work.right) / 2;
        let cy = (work.top + work.bottom) / 2;
        self.x = x0 as f64;
        self.y = y0 as f64;
        // Launch toward the center of the current monitor so it immediately rolls into view.
        self.vx = if x0 >= cx { -560.0 } else { 560.0 };
        self.vy = if y0 >= cy { -340.0 } else { 300.0 };
        self.grabbed = false;
        self.present = true;
        YARN_GONE.store(false, Ordering::Relaxed);
        YARN_CLICKED.store(false, Ordering::Relaxed);
        if self.hwnd.0.is_null() {
            self.hwnd = unsafe { create_ball() };
            self.upload_image();
        }
        self.last_xy = (i32::MIN, i32::MIN);
        self.move_window();
        unsafe { let _ = ShowWindow(self.hwnd, SW_SHOWNA); }
    }

    pub fn remove(&mut self) {
        if !self.hwnd.0.is_null() {
            unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); }
        }
        self.present = false;
        self.grabbed = false;
    }

    /// Playful impulse when the pet swats the yarn ball with a paw.
    pub fn bat(&mut self, from_x: f64, from_y: f64) {
        if !self.present || self.grabbed { return; }
        let dx = self.x - from_x;
        let dy = self.y - from_y;
        let base_ang = if dx.hypot(dy) > 1.0 { dy.atan2(dx) } else { rand_f64(0.0, std::f64::consts::TAU) };
        let ang = base_ang + rand_f64(-0.48, 0.48);
        let speed = rand_f64(460.0, 720.0);
        self.vx = ang.cos() * speed;
        self.vy = ang.sin() * speed;
    }

    /// Pure physics tick (also testable headlessly without a window).
    pub fn step_physics(&mut self, dt: f64, cursor: POINT, left: bool, bounds: (f64, f64, f64, f64)) {
        if !self.present { return; }
        if self.grabbed {
            if left {
                let dt_s = dt.max(0.004);
                let ivx = (cursor.x as f64 - self.x) / dt_s;
                let ivy = (cursor.y as f64 - self.y) / dt_s;
                self.vx = self.vx * 0.45 + ivx * 0.55;
                self.vy = self.vy * 0.45 + ivy * 0.55;
                self.x = cursor.x as f64;
                self.y = cursor.y as f64;
            } else {
                self.grabbed = false;
                let s = self.vx.hypot(self.vy);
                if s > 1800.0 {
                    self.vx *= 1800.0 / s;
                    self.vy *= 1800.0 / s;
                }
            }
            return;
        }
        let dx = self.x - cursor.x as f64;
        let dy = self.y - cursor.y as f64;
        let clicked = YARN_CLICKED.swap(false, Ordering::Relaxed);
        if left && (clicked || dx.hypot(dy) < BALL_R + 10.0) {
            self.grabbed = true;
            self.vx = 0.0;
            self.vy = 0.0;
            return;
        }
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        let damp = (-1.15 * dt).exp();
        self.vx *= damp;
        self.vy *= damp;
        if self.vx.hypot(self.vy) < 4.0 {
            self.vx = 0.0;
            self.vy = 0.0;
        }
        let (l, t, rgt, b) = bounds;
        if self.x < l + BALL_R { self.x = l + BALL_R; self.vx = self.vx.abs() * 0.78; }
        if self.x > rgt - BALL_R { self.x = rgt - BALL_R; self.vx = -self.vx.abs() * 0.78; }
        if self.y < t + BALL_R { self.y = t + BALL_R; self.vy = self.vy.abs() * 0.78; }
        if self.y > b - BALL_R { self.y = b - BALL_R; self.vy = -self.vy.abs() * 0.78; }
    }

    pub fn step(&mut self, dt: f64, cursor: POINT, left: bool) {
        if YARN_GONE.swap(false, Ordering::Relaxed) {
            self.remove();
            return;
        }
        if !self.present {
            return;
        }
        let bounds = unsafe { virtual_bounds() };
        self.step_physics(dt, cursor, left, bounds);
        self.move_window();
    }

    fn upload_image(&self) {
        if self.hwnd.0.is_null() { return; }
        unsafe {
            let n = BALL_SIZE;
            let hdc = GetDC(None);
            let mem = CreateCompatibleDC(Some(hdc));
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: n,
                    biHeight: -n,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(Some(mem), &info, DIB_RGB_COLORS, &mut bits, None, 0).unwrap_or_default();
            let old = SelectObject(mem, HGDIOBJ(bmp.0));
            if !bits.is_null() {
                let px = std::slice::from_raw_parts_mut(bits as *mut u8, (n * n * 4) as usize);
                px.fill(0);
                let cx = BALL_HALF as f32;
                let cy = BALL_HALF as f32;
                let rad = 18.0f32;
                for y in 0..n {
                    for x in 0..n {
                        let dx = x as f32 + 0.5 - cx;
                        let dy = y as f32 + 0.5 - cy;
                        let d = dx.hypot(dy);
                        let i = ((y * n + x) * 4) as usize;
                        if d <= rad + 2.8 {
                            let (r, g, b, alpha) = if d <= rad {
                                // 3D spherical lighting + criss-cross yarn strand texture
                                let nx = dx / rad;
                                let ny = dy / rad;
                                let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
                                let light = (0.58 + 0.42 * (-0.4 * nx - 0.5 * ny + 0.76 * nz)).clamp(0.42, 1.08);
                                let s1 = ((dx * 0.52 + dy * 0.30 + (ny * 3.0).sin() * 2.2) * 1.15).sin();
                                let s2 = ((dx * 0.25 - dy * 0.55 + (nx * 2.6).cos() * 2.0) * 1.15).sin();
                                let strand = 0.88 + 0.12 * s1.max(s2);
                                let shade = light * strand;
                                // Warm coral-gold yarn ball (#F2994A)
                                let rr = (242.0 * shade).clamp(0.0, 255.0);
                                let gg = (156.0 * shade).clamp(0.0, 255.0);
                                let bb = (72.0 * shade).clamp(0.0, 255.0);
                                let rim = (rad - d).clamp(0.0, 1.0);
                                (
                                    rr * rim + 255.0 * (1.0 - rim),
                                    gg * rim + 255.0 * (1.0 - rim),
                                    bb * rim + 255.0 * (1.0 - rim),
                                    1.0f32,
                                )
                            } else {
                                let edge = ((rad + 2.8 - d) / 1.4).clamp(0.0, 1.0);
                                (255.0, 255.0, 255.0, edge * 0.94)
                            };
                            let a = (alpha * 255.0).round().clamp(0.0, 255.0) as u16;
                            px[i] = ((b as u16 * a) / 255) as u8;
                            px[i + 1] = ((g as u16 * a) / 255) as u8;
                            px[i + 2] = ((r as u16 * a) / 255) as u8;
                            px[i + 3] = a as u8;
                        }
                    }
                }
            }
            let dst = POINT { x: self.x as i32 - BALL_HALF, y: self.y as i32 - BALL_HALF };
            let size = windows::Win32::Foundation::SIZE { cx: n, cy: n };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, BlendFlags: 0 };
            let _ = UpdateLayeredWindow(self.hwnd, None, Some(&dst), Some(&size), Some(mem), Some(&src), COLORREF(0), Some(&blend), ULW_ALPHA);
            SelectObject(mem, old);
            let _ = DeleteObject(HGDIOBJ(bmp.0));
            let _ = DeleteDC(mem);
            let _ = ReleaseDC(None, hdc);
        }
    }

    fn move_window(&mut self) {
        if self.hwnd.0.is_null() { return; }
        let xy = (self.x.round() as i32 - BALL_HALF, self.y.round() as i32 - BALL_HALF);
        if xy == self.last_xy { return; }
        self.last_xy = xy;
        unsafe {
            let _ = SetWindowPos(self.hwnd, None, xy.0, xy.1, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
}

impl Drop for Yarn {
    fn drop(&mut self) {
        if !self.hwnd.0.is_null() {
            unsafe { let _ = DestroyWindow(self.hwnd); }
        }
    }
}

unsafe fn virtual_bounds() -> (f64, f64, f64, f64) {
    unsafe {
        let l = GetSystemMetrics(SM_XVIRTUALSCREEN) as f64;
        let t = GetSystemMetrics(SM_YVIRTUALSCREEN) as f64;
        let w = GetSystemMetrics(SM_CXVIRTUALSCREEN) as f64;
        let h = GetSystemMetrics(SM_CYVIRTUALSCREEN) as f64;
        (l, t, l + w, t + h)
    }
}

unsafe extern "system" fn ball_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_LBUTTONDOWN => {
                YARN_CLICKED.store(true, Ordering::Relaxed);
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                YARN_GONE.store(true, Ordering::Relaxed);
                let _ = ShowWindow(hwnd, SW_HIDE);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

unsafe fn create_ball() -> HWND {
    unsafe {
        let hinst = windows::Win32::Foundation::HINSTANCE(crate::platform::module().0);
        let cls = w!("PawCursorYarn");
        let _ = RegisterClassExW(&WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(ball_proc),
            hInstance: hinst,
            hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
            lpszClassName: PCWSTR(cls.as_ptr()),
            ..Default::default()
        });
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            PCWSTR(cls.as_ptr()),
            PCWSTR(wide("Yarn").as_ptr()),
            WS_POPUP,
            0, 0, BALL_SIZE, BALL_SIZE,
            None, None, Some(hinst), None,
        ).unwrap_or_default()
    }
}
