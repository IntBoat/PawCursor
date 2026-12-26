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

/// Keeps a ball of radius `r` inside the union of `monitors`, padding only exposed outer edges
/// so irregular multi-monitor dead-space corners bounce while shared edges cross smoothly.
pub fn clamp_to_monitors(
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    r: f64,
    monitors: &[(f64, f64, f64, f64)],
) -> (f64, f64, f64, f64) {
    if monitors.is_empty() {
        return (x, y, vx, vy);
    }
    let covers = |px: f64, py: f64| {
        monitors
            .iter()
            .any(|&(l, t, rgt, b)| px >= l && px < rgt && py >= t && py < b)
    };
    let mut best = (x, y);
    let mut best_d2 = f64::INFINITY;
    for &(l, t, rgt, b) in monitors {
        let qx = x.clamp(l, (rgt - 1.0).max(l));
        let qy = y.clamp(t, (b - 1.0).max(t));
        let x0 = (qx - r).max(l);
        let x1 = (qx + r).min(rgt);
        let y0 = (qy - r).max(t);
        let y1 = (qy + r).min(b);
        let shared_y = |px: f64| covers(px, y0) && covers(px, qy) && covers(px, (y1 - 1e-6).max(y0));
        let shared_x = |py: f64| covers(x0, py) && covers(qx, py) && covers((x1 - 1e-6).max(x0), py);
        let mut pl = if shared_y(l - 1.0) { l } else { l + r };
        let mut pr = if shared_y(rgt + 1.0) { rgt } else { rgt - r };
        let mut pt = if shared_x(t - 1.0) { t } else { t + r };
        let mut pb = if shared_x(b + 1.0) { b } else { b - r };
        if pl > pr {
            let mid = (l + rgt) * 0.5;
            pl = mid;
            pr = mid;
        }
        if pt > pb {
            let mid = (t + b) * 0.5;
            pt = mid;
            pb = mid;
        }
        if x >= pl && x <= pr && y >= pt && y <= pb {
            return (x, y, vx, vy);
        }
        let cx = x.clamp(pl, pr);
        let cy = y.clamp(pt, pb);
        let d2 = (cx - x) * (cx - x) + (cy - y) * (cy - y);
        if d2 < best_d2 {
            best_d2 = d2;
            best = (cx, cy);
        }
    }
    let (cx, cy) = best;
    let nvx = if cx > x {
        vx.abs() * 0.78
    } else if cx < x {
        -vx.abs() * 0.78
    } else {
        vx
    };
    let nvy = if cy > y {
        vy.abs() * 0.78
    } else if cy < y {
        -vy.abs() * 0.78
    } else {
        vy
    };
    (cx, cy, nvx, nvy)
}

pub struct Yarn {
    hwnd: HWND,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    scale: f64,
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
            scale: 1.0,
            last_xy: (i32::MIN, i32::MIN),
            grabbed: false,
            present: false,
        }
    }

    fn ball_half(&self) -> i32 {
        ((BALL_HALF as f64 * self.scale).round() as i32).max(8)
    }

    fn ball_size(&self) -> i32 {
        self.ball_half() * 2
    }

    fn ball_r(&self) -> f64 {
        BALL_R * self.scale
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
        let scale = crate::platform::dpi_scale(x0, y0).clamp(0.75, 4.0);
        let scale_changed = (scale - self.scale).abs() > 0.01;
        self.scale = scale;
        let created = self.hwnd.0.is_null();
        if created {
            self.hwnd = unsafe { create_ball() };
        }
        if created || scale_changed {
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
        self.step_physics_with_monitors(dt, cursor, left, &[bounds]);
    }

    fn step_physics_with_monitors(
        &mut self,
        dt: f64,
        cursor: POINT,
        left: bool,
        monitors: &[(f64, f64, f64, f64)],
    ) {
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
        let r = self.ball_r();
        let dx = self.x - cursor.x as f64;
        let dy = self.y - cursor.y as f64;
        let clicked = YARN_CLICKED.swap(false, Ordering::Relaxed);
        if left && (clicked || dx.hypot(dy) < r + 10.0) {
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
        let (cx, cy, nvx, nvy) = clamp_to_monitors(self.x, self.y, self.vx, self.vy, r, monitors);
        self.x = cx;
        self.y = cy;
        self.vx = nvx;
        self.vy = nvy;
    }

    pub fn step(&mut self, dt: f64, cursor: POINT, left: bool) {
        if YARN_GONE.swap(false, Ordering::Relaxed) {
            self.remove();
            return;
        }
        if !self.present {
            return;
        }
        let monitors: Vec<(f64, f64, f64, f64)> = crate::platform::monitor_rects()
            .into_iter()
            .map(|rc| (rc.left as f64, rc.top as f64, rc.right as f64, rc.bottom as f64))
            .collect();
        self.step_physics_with_monitors(dt, cursor, left, &monitors);
        let next_scale = crate::platform::dpi_scale(self.x.round() as i32, self.y.round() as i32).clamp(0.75, 4.0);
        if (next_scale - self.scale).abs() > 0.01 {
            self.scale = next_scale;
            self.last_xy = (i32::MIN, i32::MIN);
            self.upload_image();
        }
        self.move_window();
    }

    fn upload_image(&self) {
        if self.hwnd.0.is_null() { return; }
        unsafe {
            let n = self.ball_size();
            let half = self.ball_half();
            let s = self.scale as f32;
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
                let cx = half as f32;
                let cy = half as f32;
                let rad = 18.0f32 * s;
                let halo = 2.8f32 * s;
                for y in 0..n {
                    for x in 0..n {
                        let dx = x as f32 + 0.5 - cx;
                        let dy = y as f32 + 0.5 - cy;
                        let d = dx.hypot(dy);
                        let i = ((y * n + x) * 4) as usize;
                        if d <= rad + halo {
                            let (r, g, b, alpha) = if d <= rad {
                                // 3D spherical lighting + criss-cross yarn strand texture
                                let nx = dx / rad;
                                let ny = dy / rad;
                                let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
                                let lx = dx / s;
                                let ly = dy / s;
                                let light = (0.58 + 0.42 * (-0.4 * nx - 0.5 * ny + 0.76 * nz)).clamp(0.42, 1.08);
                                let s1 = ((lx * 0.52 + ly * 0.30 + (ny * 3.0).sin() * 2.2) * 1.15).sin();
                                let s2 = ((lx * 0.25 - ly * 0.55 + (nx * 2.6).cos() * 2.0) * 1.15).sin();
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
                                let edge = ((rad + halo - d) / (1.4 * s)).clamp(0.0, 1.0);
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
            let dst = POINT { x: self.x.round() as i32 - half, y: self.y.round() as i32 - half };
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
        let half = self.ball_half();
        let xy = (self.x.round() as i32 - half, self.y.round() as i32 - half);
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
