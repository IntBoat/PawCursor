#![windows_subsystem = "windows"]

mod follower;
mod i18n;
mod model;
mod overlay;
mod platform;
mod pose;
mod render;
mod selftest;
mod sound;
mod studio;
mod yarn;

use follower::{Follower, MouseSample};
use model::Model;
use overlay::{Overlay, ID_AUTOSTART, ID_QUIT, ID_STUDIO, ID_TOGGLE, ID_YARN, MENU_HIT, MENU_OPEN, TRAY_ENABLED, TRAY_LANG, WM_APP_TOGGLE};
use pose::{Act, CANVAS_H, CANVAS_W, ORIGIN_U, build_rig, frac};
use render::Renderer;
use std::cell::RefCell;
use std::env;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency},
    System::Threading::{
        CreateWaitableTimerExW, INFINITE, SetWaitableTimer,
        CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS,
    },
    UI::WindowsAndMessaging::{
        DispatchMessageW, MSG, MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW, QS_ALLINPUT,
        TranslateMessage,
    },
};

fn cat_box(scale: f64, size: f64) -> (f64, i32, i32) {
    let z = scale * size;
    let w = (CANVAS_W as f64 * z).ceil() as i32 + 1;
    let h = (CANVAS_H as f64 * z).ceil() as i32 + 1;
    (z, w, h)
}

fn rect_to_world(x: i32, y: i32, h: i32, scale: f64, z: f64) -> glam::Vec2 {
    let pos_x = (x as f64 + ORIGIN_U.x as f64 * z) / scale;
    let pos_y = -((y + h) as f64 - ORIGIN_U.y as f64 * z) / scale;
    glam::Vec2::new(pos_x as f32, pos_y as f32)
}

fn fg_window(overlay: windows::Win32::Foundation::HWND) -> Option<(windows::Win32::Foundation::HWND, windows::Win32::Foundation::RECT)> {
    let fg = platform::foreground();
    if fg.0.is_null() || fg == overlay || platform::iconic(fg) || platform::is_tool_window(fg) { return None; }
    let rc = platform::window_rect(fg)?;
    if rc.right - rc.left < 80 || rc.bottom - rc.top < 80 { return None; }
    Some((fg, rc))
}

fn caret_target(scale: f64, size: f64) -> Option<glam::Vec2> {
    let (kx, ky, kw, kh) = platform::caret_rect()?;
    let (z, w, h) = cat_box(scale, size);
    let (x, y) = platform::beside_caret(kx, ky, kw, kh, w, h, platform::work_area(kx, ky));
    Some(rect_to_world(x, y, h, scale, z))
}

struct App {
    model: Model,
    follower: Follower,
    renderer: Renderer,
    overlay: Overlay,
    yarn: yarn::Yarn,
    cursor_guard: platform::SystemCursorGuard,
    _hooks: platform::Hooks,
    scale: f64,
    freq: i64,
    last: i64,
    last_vol: Instant,
    last_vol_state: Option<(f32, bool)>,
    last_vol_key_at: Instant,
    last_busy: Instant,
    busy: bool,
    bubble_text: String,
    bubble_until: Instant,
    prev_act: Act,
    last_save: Instant,
    typing: bool,
    typing_mouse: (i32, i32),
    aside: Option<(i32, i32, glam::Vec2)>,
    aside_hwnd: isize,
    caret_pos: Option<glam::Vec2>,
    poll_at: Instant,
    last_mouse: Option<(i32, i32)>,
    last_draw: Instant,
    last_draw_rect: (i32, i32, i32, i32),
    last_draw_act: Act,
    yarn_bat_at: Instant,
    yarn_paw_right: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn modal_tick() {
    APP.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut() && let Some(app) = guard.as_mut() {
            app.step(true);
        }
    });
}

impl App {
    fn new() -> Self {
        let model = Model::load();
        TRAY_LANG.store(i18n::Lang::parse(&model.settings.lang).index(), Ordering::Relaxed);
        TRAY_ENABLED.store(model.settings.enabled, Ordering::Relaxed);
        let mut follower = Follower::default();
        follower.size = model.settings.size / 100.0;
        platform::TRACK_KEYS.store(model.settings.hide_typing || model.settings.follow_caret, Ordering::Relaxed);
        let (mx, my) = platform::cursor_pos();
        let scale = platform::dpi_scale(mx, my);
        follower.jump(glam::Vec2::new(mx as f32 / scale as f32, -(my as f32) / scale as f32));
        let mut freq = 0i64;
        let mut last = 0i64;
        unsafe {
            let _ = QueryPerformanceFrequency(&mut freq);
            let _ = QueryPerformanceCounter(&mut last);
        }
        let renderer = Renderer::new();
        platform::trim_working_set();
        Self {
            model,
            follower,
            renderer,
            overlay: Overlay::new(),
            yarn: yarn::Yarn::new(),
            cursor_guard: platform::SystemCursorGuard::new(),
            _hooks: platform::Hooks::install(),
            scale,
            freq,
            last,
            last_vol: Instant::now(),
            last_vol_state: platform::volume_state(),
            last_vol_key_at: Instant::now() - Duration::from_secs(1),
            last_busy: Instant::now() - Duration::from_secs(1),
            busy: false,
            bubble_text: String::new(),
            bubble_until: Instant::now(),
            prev_act: Act::Idle,
            last_save: Instant::now(),
            typing: false,
            typing_mouse: (mx, my),
            aside: None,
            aside_hwnd: 0,
            caret_pos: None,
            poll_at: Instant::now(),
            last_mouse: Some((mx, my)),
            last_draw: Instant::now(),
            last_draw_rect: (0, 0, 0, 0),
            last_draw_act: Act::Idle,
            yarn_bat_at: Instant::now() - Duration::from_secs(2),
            yarn_paw_right: false,
        }
    }

    fn toggle(&mut self) {
        self.model.settings.enabled = !self.model.settings.enabled;
        self.model.dirty = true;
        TRAY_ENABLED.store(self.model.settings.enabled, Ordering::Relaxed);
        self.overlay.show(self.model.settings.enabled);
    }

    fn step(&mut self, modal: bool) -> (bool, i64) {
        let mut now = 0i64;
        unsafe { let _ = QueryPerformanceCounter(&mut now); }
        let dt = if self.freq > 0 && self.last > 0 {
            ((now - self.last) as f64 / self.freq as f64).clamp(0.001, 0.05)
        } else {
            1.0 / 60.0
        };
        self.last = now;

        if !modal {
            let hit = MENU_HIT.swap(0, Ordering::Relaxed);
            match hit {
                ID_TOGGLE => self.toggle(),
                ID_STUDIO => studio::open(&self.model),
                ID_YARN => self.yarn.toggle(),
                ID_AUTOSTART => {
                    platform::set_autostart(!platform::autostart_on());
                    studio::sync_autostart();
                }
                ID_QUIT => {
                    self.model.save();
                    return (false, now);
                }
                _ => {}
            }
            if let Some(updated) = studio::poll() {
                self.model = updated;
                self.model.dirty = true;
                TRAY_LANG.store(i18n::Lang::parse(&self.model.settings.lang).index(), Ordering::Relaxed);
                TRAY_ENABLED.store(self.model.settings.enabled, Ordering::Relaxed);
            }
        }
        studio::tick(dt as f32, &self.model);

        if !self.model.settings.enabled {
            self.overlay.show(false);
            self.overlay.hide_bubble();
            self.cursor_guard.sync(platform::desired_pointer_mode(
                false,
                self.model.settings.hide_pointer,
                self.model.settings.show_dot,
                studio::is_open(),
                MENU_OPEN.load(Ordering::Relaxed),
            ));
            let _ = platform::take_counts();
            let _ = platform::take_volume_keys();
            if !modal && self.model.dirty && self.last_save.elapsed() > Duration::from_secs(1) {
                self.model.save();
                self.last_save = Instant::now();
            }
            return (true, now);
        }

        let (lc, rc, oc, sc, keys) = platform::take_counts();
        let (vu, vd, vm) = platform::take_volume_keys();
        let volume = if vu > 0 {
            self.last_vol_key_at = Instant::now();
            Some(1.0)
        } else if vd > 0 || vm > 0 {
            self.last_vol_key_at = Instant::now();
            Some(0.0)
        } else if self.last_vol.elapsed() > Duration::from_millis(200) {
            self.last_vol = Instant::now();
            let cur = platform::volume_state();
            let ev = match (self.last_vol_state, cur) {
                (Some(prev), Some(cur)) => {
                    platform::wasapi_volume_event(self.last_vol_key_at.elapsed(), prev, cur)
                }
                _ => None,
            };
            self.last_vol_state = cur;
            ev
        } else {
            None
        };
        let (cx, cy) = platform::cursor_pos();
        let mouse_moved = if self.typing {
            (cx - self.typing_mouse.0).abs() + (cy - self.typing_mouse.1).abs() > 24
        } else {
            self.last_mouse.is_some_and(|(x, y)| (cx - x).abs() + (cy - y).abs() > 4)
        };
        self.last_mouse = Some((cx, cy));
        let next = platform::dpi_scale(cx, cy);
        if (next - self.scale).abs() > 0.01 {
            self.follower.jump(glam::Vec2::new(
                self.follower.pos.x * (self.scale / next) as f32,
                self.follower.pos.y * (self.scale / next) as f32,
            ));
            self.scale = next;
        }
        let (left, right, other) = platform::buttons();
        let studio_fg = studio::is_open() && platform::foreground() == studio::hwnd();
        let mode_hide = self.model.settings.hide_typing;
        let mode_caret = !mode_hide && self.model.settings.follow_caret;
        platform::TRACK_KEYS.store(mode_hide || mode_caret, Ordering::Relaxed);
        if mouse_moved || lc + rc + oc > 0 || sc != 0 || (!mode_hide && !mode_caret) || studio_fg {
            self.typing = false;
            self.aside = None;
            self.aside_hwnd = 0;
            self.caret_pos = None;
        }
        if !mode_hide { self.aside = None; self.aside_hwnd = 0; }
        if !mode_caret { self.caret_pos = None; }
        if keys > 0 && (mode_hide || mode_caret) && !studio_fg && !self.typing {
            self.typing = true;
            self.typing_mouse = (cx, cy);
            self.aside = None;
            self.aside_hwnd = 0;
            self.caret_pos = None;
        }
        self.follower.size = self.model.settings.size / 100.0;
        let cat_size = self.follower.size * self.follower.shrink;
        if self.typing && mode_hide && !studio_fg {
            let fg_now = platform::foreground().0 as isize;
            if self.aside.is_none() || fg_now != self.aside_hwnd || self.poll_at.elapsed() > Duration::from_millis(160) {
                if let Some((fg, rc)) = fg_window(self.overlay.hwnd) {
                    let cur_fg = fg.0 as isize;
                    let (z, w, h) = cat_box(self.scale, cat_size);
                    let work = platform::work_area((rc.left + rc.right) / 2, (rc.top + rc.bottom) / 2);
                    let caret = platform::caret_rect();
                    let aside_xy = self.aside.map(|(rx, ry, _)| (rx, ry));
                    if platform::need_aside_move(aside_xy, self.aside_hwnd, cur_fg, rc, work, w, h, caret) {
                        let (ref_x, ref_y) = if self.aside.is_none() {
                            (cx, cy)
                        } else {
                            ((self.follower.pos.x as f64 * self.scale) as i32, (-self.follower.pos.y as f64 * self.scale) as i32)
                        };
                        let (x, y) = platform::aside_spot(rc, work, w, h, ref_x, ref_y, caret);
                        self.aside = Some((x, y, rect_to_world(x, y, h, self.scale, z)));
                        self.aside_hwnd = cur_fg;
                    }
                }
                self.poll_at = Instant::now();
            }
        } else if self.typing && mode_caret && !studio_fg
            && (keys > 0 || self.caret_pos.is_none() || self.poll_at.elapsed() > Duration::from_millis(60))
        {
            if let Some(target) = caret_target(self.scale, cat_size)
                && self.caret_pos.is_none_or(|prev| prev.distance(target) > 2.0)
            {
                self.caret_pos = Some(target);
            }
            self.poll_at = Instant::now();
        }
        self.yarn.step(dt, windows::Win32::Foundation::POINT { x: cx, y: cy }, left);
        yarn::YARN_PRESENT.store(self.yarn.present(), Ordering::Relaxed);

        let mut p = glam::Vec2::new(cx as f32 / self.scale as f32, -(cy as f32) / self.scale as f32);
        let mut park = false;
        let mut rest = false;
        let mut f_left = left;
        let mut f_lc = lc;
        let mut f_rc = rc;
        if let Some((_, _, target)) = self.aside {
            p = target;
            park = true;
            rest = true;
        } else if let Some(target) = self.caret_pos {
            p = target;
            park = true;
        } else if self.yarn.present() && !studio_fg {
            let (yx, yy) = self.yarn.pos();
            let yp = glam::Vec2::new(yx as f32 / self.scale as f32, -(yy as f32) / self.scale as f32);
            p = yp;
            if self.yarn.grabbed() {
                f_left = false;
                f_lc = 0;
            } else if self.follower.pos.distance(yp) < 42.0 && self.yarn_bat_at.elapsed() > Duration::from_millis(520) {
                self.yarn.bat(self.follower.pos.x as f64 * self.scale, -self.follower.pos.y as f64 * self.scale);
                self.yarn_bat_at = Instant::now();
                self.yarn_paw_right = !self.yarn_paw_right;
                if self.yarn_paw_right { f_rc = f_rc.max(1); } else { f_lc = f_lc.max(1); }
            }
        }
        if self.last_busy.elapsed() > Duration::from_millis(100) {
            self.last_busy = Instant::now();
            self.busy = platform::cursor_busy();
        }
        let sample = MouseSample {
            p,
            left: f_left, right, other,
            left_clicks: f_lc, right_clicks: f_rc, other_clicks: oc,
            scroll: platform::scroll_notches(sc),
            volume,
            busy: self.busy,
            small: false,
            park,
            rest,
        };
        self.follower.allow_sleep = self.model.settings.naps && !self.yarn.present();
        self.follower.run_speed = self.model.settings.run_speed;
        self.follower.step(dt, sample);

        let (z, w, h) = cat_box(self.scale, self.follower.size * self.follower.shrink);
        if let Some(cue) = self.follower.cue {
            sound::play(cue, self.model.current().animal, self.model.settings.sounds, self.model.settings.sound_volume);
            if cue == Act::Fall {
                self.bubble_text = self.model.current().word.clone();
                self.bubble_until = Instant::now() + Duration::from_millis(900);
            }
        }
        if let Some(loud) = self.follower.meow_cue {
            sound::play_voice(
                self.model.current().animal,
                loud > 0.5,
                self.model.settings.sounds,
                self.model.settings.sound_volume,
            );
            self.bubble_until = Instant::now();
        }
        if self.follower.anim.act != self.prev_act && self.follower.anim.act == Act::Sleep {
            self.bubble_text = "Zzz".to_string();
            self.bubble_until = Instant::now() + Duration::from_secs(2);
        }
        self.prev_act = self.follower.anim.act;

        let sx = (self.follower.pos.x as f64 * self.scale) as i32;
        let sy = (-self.follower.pos.y as f64 * self.scale) as i32;
        let head_offset = (115.0 * z).round() as i32;
        let meow_lvl = self.follower.anim.meow_level();
        if self.follower.anim.meow_active() && meow_lvl > 0.05 {
            let loud = self.follower.anim.meow_loud();
            let word = overlay::format_meow_word(&self.model.current().word, loud);
            let bscale = self.scale as f32 * (0.78 + (1.0 - 0.78) * loud.clamp(0.0, 1.0));
            let alpha = pose::smooth(meow_lvl / 0.35);
            self.overlay.update_bubble(&word, sx, sy - head_offset, bscale, alpha);
        } else if Instant::now() <= self.bubble_until && !self.bubble_text.is_empty() {
            self.overlay.update_bubble(&self.bubble_text, sx, sy - head_offset, self.scale as f32, 1.0);
        } else {
            self.overlay.hide_bubble();
        }

        let show = self.model.settings.enabled;
        self.overlay.show(show);
        if show {
            let x = (self.follower.pos.x as f64 * self.scale - ORIGIN_U.x as f64 * z).floor() as i32;
            let y = (-self.follower.pos.y as f64 * self.scale + ORIGIN_U.y as f64 * z).ceil() as i32 - h;
            let rect = (x, y, w, h);
            let act = self.follower.anim.act;
            let calm_ms = if matches!(act, Act::Sit | Act::Sleep) {
                Some(50)
            } else if act == Act::Idle && self.follower.idle > 0.6 {
                Some(33)
            } else {
                None
            };
            let calm = calm_ms.is_some_and(|ms| {
                !self.follower.anim.meow_active()
                    && rect == self.last_draw_rect
                    && act == self.last_draw_act
                    && !self.model.dirty
                    && self.last_draw.elapsed() < Duration::from_millis(ms)
            });
            if !calm {
                let style = self.model.current();
                let drawn = if style.animal == model::Animal::Picture {
                    let ok = self.renderer.draw_sticker(
                        style,
                        self.follower.anim.pose,
                        self.follower.anim.heading + self.follower.anim.spin(),
                        w as u32,
                        h as u32,
                        z as f32,
                    );
                    if ok {
                        self.renderer.draw_fx(
                            act,
                            self.follower.anim.t,
                            self.follower.anim.time,
                            glam::Vec2::new(ORIGIN_U.x, ORIGIN_U.y + 52.0),
                            &style.accent,
                            z as f32,
                        );
                    }
                    ok
                } else {
                    let spinner = if act == Act::Loading { frac(self.follower.anim.time * 1.1) } else { -1.0 };
                    let rig = build_rig(
                        self.follower.anim.pose, style, self.follower.anim.heading + self.follower.anim.spin(),
                        self.follower.anim.eyes(), spinner, self.follower.anim.time, 0.0,
                    );
                    let ok = self.renderer.draw(&rig.prims, &rig.u, w as u32, h as u32, z as f32);
                    if ok {
                        self.renderer.draw_taps(act, self.follower.anim.t, self.follower.anim.heading, rig.paw, z as f32);
                        self.renderer.draw_fx(act, self.follower.anim.t, self.follower.anim.time, glam::Vec2::new(rig.u.head_c[0], rig.u.head_c[1]), &style.accent, z as f32);
                    }
                    ok
                };
                if drawn {
                    self.renderer.present(self.overlay.hwnd, x, y, w, h, self.model.settings.opacity);
                    self.last_draw = Instant::now();
                    self.last_draw_rect = rect;
                    self.last_draw_act = act;
                }
            }
            self.cursor_guard.sync(platform::desired_pointer_mode(
                self.model.settings.enabled,
                self.model.settings.hide_pointer,
                self.model.settings.show_dot,
                studio::is_open(),
                MENU_OPEN.load(Ordering::Relaxed),
            ));
        }
        if !modal && self.model.dirty && self.last_save.elapsed() > Duration::from_secs(1) {
            self.model.save();
            self.last_save = Instant::now();
        }
        (true, now)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--logictest" || a == "--selftest") {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn AttachConsole(dw_process_id: u32) -> i32;
        }
        unsafe { let _ = AttachConsole(0xFFFF_FFFF); }
        std::process::exit(if selftest::run() { 0 } else { 1 });
    }

    let Some(_instance_guard) = platform::acquire_single_instance() else {
        return;
    };

    platform::dpi_aware();
    let app = App::new();
    let freq = app.freq;
    APP.with(|cell| *cell.borrow_mut() = Some(app));
    overlay::set_frame_tick(Some(modal_tick));

    let timer = unsafe {
        CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0).ok()
    };
    let drain_messages = || -> bool {
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_APP_TOGGLE {
                    APP.with(|cell| {
                        if let Ok(mut g) = cell.try_borrow_mut() && let Some(a) = g.as_mut() {
                            a.toggle();
                        }
                    });
                }
                let _ = TranslateMessage(&msg);
                let _ = DispatchMessageW(&msg);
                if msg.message == 0x0012 { // WM_QUIT
                    return true;
                }
            }
            false
        }
    };

    unsafe {
        loop {
            if drain_messages() {
                APP.with(|cell| { if let Some(a) = cell.borrow_mut().as_mut() { a.model.save(); } });
                break;
            }
            let (keep, now, slow) = APP.with(|cell| {
                cell.borrow_mut().as_mut().map_or((false, 0, false), |a| {
                    let (k, n) = a.step(false);
                    let s = !studio::is_open()
                        && (!a.model.settings.enabled
                            || (matches!(a.follower.anim.act, Act::Sleep | Act::Sit)
                                && !a.follower.anim.meow_active()));
                    (k, n, s)
                })
            });
            if !keep { break; }
            let target = if slow { 1.0 / 30.0 } else { 1.0 / 60.0 };
            let deadline = now + (target * freq as f64).round() as i64;
            let mut quit = false;
            loop {
                if drain_messages() {
                    quit = true;
                    break;
                }
                let mut cur = 0i64;
                let _ = QueryPerformanceCounter(&mut cur);
                let rem = if freq > 0 { (deadline - cur) as f64 / freq as f64 } else { 0.0 };
                if rem <= 0.0005 { break; }
                if let Some(t) = timer {
                    let due = -((rem * 10_000_000.0).round() as i64).max(1);
                    if SetWaitableTimer(t, &due, 0, None, None, false).is_ok() {
                        let handles: [HANDLE; 1] = [t];
                        let _ = MsgWaitForMultipleObjects(Some(&handles), false, INFINITE, QS_ALLINPUT);
                    } else {
                        let _ = MsgWaitForMultipleObjects(None, false, (rem * 1000.0).ceil() as u32, QS_ALLINPUT);
                    }
                } else {
                    let _ = MsgWaitForMultipleObjects(None, false, (rem * 1000.0).ceil() as u32, QS_ALLINPUT);
                }
            }
            if quit {
                APP.with(|cell| { if let Some(a) = cell.borrow_mut().as_mut() { a.model.save(); } });
                break;
            }
        }
        if let Some(t) = timer {
            let _ = CloseHandle(t);
        }
    }
    overlay::set_frame_tick(None);
    APP.with(|cell| *cell.borrow_mut() = None);
}
