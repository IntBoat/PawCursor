use crate::model::{Accessory, Animal, Style, hex_to_rgba, rand_f32};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use std::f32::consts::PI;

pub const CANVAS_W: f32 = 240.0;
pub const CANVAS_H: f32 = 220.0;
pub const ORIGIN_U: Vec2 = Vec2::new(120.0, 58.0);
const CAM_S: f32 = 0.42;
const CAM_C: f32 = 0.9075;
const MEOW_DUR: f32 = 1.1;

#[inline]
pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
#[inline]
pub fn smooth(x: f32) -> f32 {
    let t = clamp01(x);
    t * t * (3.0 - 2.0 * t)
}
#[inline]
fn bump(x: f32, c: f32, w: f32) -> f32 {
    (1.0 - ((x - c) / w).powi(2)).max(0.0).powi(2)
}
pub fn meow_envelope(u: f32) -> f32 {
    smooth((u - 0.03) / 0.14) * (1.0 - smooth((u - 0.72) / 0.23)) - 0.16 * bump(u, 0.03, 0.05)
}
#[inline]
pub fn frac(x: f32) -> f32 {
    x - x.floor()
}
#[inline]
pub fn wrap_angle(a: f32) -> f32 {
    let mut x = a % (2.0 * PI);
    if x > PI {
        x -= 2.0 * PI;
    }
    if x < -PI {
        x += 2.0 * PI;
    }
    x
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Act {
    Idle,
    Walk,
    Run,
    Sit,
    Loading,
    Sleep,
    Wake,
    LeftPaw,
    RightPaw,
    BothPaws,
    Drag,
    Fall,
    Purr,
    Stretch,
    Meow,
    Roll,
}

impl Act {
    pub const ALL: [Act; 16] = [
        Act::Idle,
        Act::Walk,
        Act::Run,
        Act::Sit,
        Act::Loading,
        Act::Sleep,
        Act::Wake,
        Act::LeftPaw,
        Act::RightPaw,
        Act::BothPaws,
        Act::Drag,
        Act::Fall,
        Act::Purr,
        Act::Stretch,
        Act::Meow,
        Act::Roll,
    ];

    pub fn duration(self) -> Option<f32> {
        match self {
            Act::LeftPaw | Act::RightPaw => Some(0.42),
            Act::BothPaws => Some(0.52),
            Act::Fall => Some(3.6),
            Act::Purr => Some(2.6),
            Act::Wake => Some(2.8),
            Act::Stretch => Some(2.8),
            Act::Meow => Some(MEOW_DUR),
            _ => None,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Pose {
    pub hip: [f32; 3],
    pub chest: [f32; 3],
    pub head: [f32; 3],
    pub fl: [f32; 3],
    pub fr: [f32; 3],
    pub hl: [f32; 3],
    pub hr: [f32; 3],
    pub tail_base: [f32; 3],
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub head_roll: f32,
    pub ear_back: f32,
    pub tail_up: f32,
    pub tail_curl: f32,
    pub tail_side: f32,
    pub tail_side_curl: f32,
    pub roll_x: f32,
    pub roll_y: f32,
    pub lift: f32,
    pub hip_r: f32,
    pub chest_r: f32,
    pub eye_open: f32,
    pub mouth: f32,
    pub tuck: f32,
    pub squash: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            hip: [-17.0, 0.0, 33.0],
            chest: [11.0, 0.0, 34.0],
            head: [23.0, 0.0, 58.0],
            fl: [13.0, 7.0, 5.0],
            fr: [13.0, -7.0, 5.0],
            hl: [-20.0, 7.5, 5.0],
            hr: [-20.0, -7.5, 5.0],
            tail_base: [-11.0, 0.0, 7.0],
            head_yaw: 0.0,
            head_pitch: 0.24,
            head_roll: 0.0,
            ear_back: 0.0,
            tail_up: 0.98,
            tail_curl: 0.135,
            tail_side: 0.0,
            tail_side_curl: 0.0,
            roll_x: 0.0,
            roll_y: 0.0,
            lift: 0.0,
            hip_r: 14.5,
            chest_r: 13.5,
            eye_open: 1.0,
            mouth: 0.0,
            tuck: 0.0,
            squash: 0.0,
        }
    }
}

impl Pose {
    fn spring(a: &mut Pose, v: &mut Pose, goal: Pose, rate: f32, dt: f32) {
        let steps = (dt * 240.0).ceil().max(1.0) as i32;
        let h = dt / steps as f32;
        let speed = [
            1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.82, 0.82, 0.82, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5,
            1.5, 1.5, 1.5, 1.5, 1.5, 1.0, 1.0, 1.0, 0.8, 0.8, 0.7, 0.95, 0.55, 0.42, 0.5, 0.4, 0.8,
            0.8, 1.0, 1.0, 1.0, 2.0, 1.4, 1.2, 0.9,
        ];
        let calm = [
            0.68, 0.68, 0.68, 0.68, 0.68, 0.68, 0.55, 0.55, 0.55, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
            1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.6, 0.5, 0.5, 0.35, 0.75, 0.7, 0.5, 0.55,
            0.8, 1.0, 0.8, 0.6, 0.6, 1.0, 0.7, 1.0, 0.34,
        ];
        let x: &mut [f32] = bytemuck::cast_slice_mut(std::slice::from_mut(a));
        let u: &mut [f32] = bytemuck::cast_slice_mut(std::slice::from_mut(v));
        let g: &[f32] = bytemuck::cast_slice(std::slice::from_ref(&goal));
        for i in 0..x.len() {
            let w = rate * speed[i];
            for _ in 0..steps {
                u[i] = (u[i] + w * w * h * (g[i] - x[i])) / (1.0 + 2.0 * calm[i] * w * h);
                x[i] += u[i] * h;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EyeMode {
    Open = 0,
    Happy = 1,
    Closed = 2,
    Dizzy = 3,
}

pub struct Animator {
    pub act: Act,
    pub t: f32,
    pub time: f32,
    pub pose: Pose,
    pub heading: f32,
    pub phase: f32,
    pub gait: f32,
    pub held: bool,
    pub roll_angle: f32,
    pub roll_speed: f32,
    meow_active: bool,
    meow_t: f32,
    meow_clock: f32,
    meow_loud: f32,
    meow_to: f32,
    motion: Pose,
    blink_at: f32,
    twitch_at: f32,
}

impl Default for Animator {
    fn default() -> Self {
        Self {
            act: Act::Idle,
            t: 0.0,
            time: 0.0,
            pose: Pose::default(),
            heading: -2.3,
            phase: 0.0,
            gait: 1.3,
            held: false,
            roll_angle: 0.0,
            roll_speed: 5.0,
            meow_active: false,
            meow_t: 0.0,
            meow_clock: 0.0,
            meow_loud: 0.0,
            meow_to: 0.0,
            motion: Pose::zeroed(),
            blink_at: 2.0,
            twitch_at: 3.0,
        }
    }
}

impl Animator {
    pub fn finished(&self) -> bool {
        self.act.duration().is_some_and(|d| self.t >= d)
    }

    pub fn trigger_meow(&mut self, loud: f32) {
        if self.act == Act::Fall {
            return;
        }
        let loud = clamp01(loud);
        if !self.meow_active {
            self.meow_active = true;
            self.meow_t = 0.0;
            self.meow_clock = 0.0;
            self.meow_loud = loud;
            self.meow_to = loud;
        } else {
            self.meow_to = loud;
            if self.meow_t > 0.72 {
                let cur = meow_envelope(self.meow_t);
                let (mut lo, mut hi) = (0.05_f32, 0.17_f32);
                for _ in 0..12 {
                    let mid = 0.5 * (lo + hi);
                    if meow_envelope(mid) < cur {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                self.meow_t = lo;
            } else if self.meow_t > 0.17 {
                self.meow_t = 0.17;
            }
        }
    }

    pub fn meow_active(&self) -> bool {
        self.meow_active
    }

    pub fn meow_loud(&self) -> f32 {
        self.meow_loud
    }

    pub fn meow_level(&self) -> f32 {
        if self.meow_active {
            clamp01(meow_envelope(self.meow_t))
        } else {
            0.0
        }
    }

    pub fn play(&mut self, a: Act, restart: bool) {
        if a == self.act && !restart {
            return;
        }
        if a == Act::BothPaws {
            self.motion.squash += 2.4;
        }
        if a == Act::Fall {
            self.meow_active = false;
            self.meow_t = 0.0;
        }
        self.act = a;
        self.t = 0.0;
        if a == Act::Roll {
            self.roll_angle = 0.0;
        }
    }

    pub fn snap(&mut self) {
        self.pose = self.target();
    }

    pub fn seek(&mut self, x: f32) {
        self.t = x;
        self.time = x;
        self.phase = x * self.gait;
        self.roll_angle = x * self.roll_speed;
        self.motion = Pose::zeroed();
        self.snap();
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        self.t += dt;
        if let Some(d) = self.act.duration()
            && self.t > d
        {
            self.t = d;
        }
        self.phase = frac(self.phase + self.gait * dt);
        if self.meow_active {
            self.meow_t += dt / MEOW_DUR;
            self.meow_clock += dt;
            self.meow_loud += (self.meow_to - self.meow_loud) * (1.0 - (-dt / 0.05).exp());
            if self.meow_t >= 1.0 || self.act == Act::Fall {
                self.meow_active = false;
                self.meow_t = 0.0;
            }
        }
        if self.act == Act::Roll {
            self.roll_angle += self.roll_speed * dt;
        }
        if self.time > self.blink_at + 0.16 {
            self.blink_at = self.time + rand_f32(1.8, 4.5);
        }
        if self.time > self.twitch_at + 0.25 {
            self.twitch_at = self.time + rand_f32(2.5, 6.0);
        }
        let rate: f32 = match self.act {
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => 46.0,
            Act::Walk | Act::Run | Act::Drag | Act::Roll => 34.0,
            Act::Sleep | Act::Sit | Act::Loading => 11.0,
            _ => 19.0,
        };
        if self.act != Act::Roll && self.pose.roll_y.abs() > PI {
            self.pose.roll_y = wrap_angle(self.pose.roll_y);
            self.motion.roll_y = 0.0;
        }
        let goal = self.target();
        let keep_roll = self.act == Act::Roll;
        Pose::spring(&mut self.pose, &mut self.motion, goal, rate, dt.min(0.05));
        if keep_roll {
            self.pose.roll_y = goal.roll_y;
            self.motion.roll_y = 0.0;
        }
        self.pose.squash = self.pose.squash.clamp(-0.22, 0.2);
        self.pose.eye_open = clamp01(self.pose.eye_open);
        self.pose.mouth = self.pose.mouth.max(0.0);
        self.pose.tuck = clamp01(self.pose.tuck);
        self.pose.ear_back = self.pose.ear_back.clamp(-0.15, 1.0);
        if self.act != Act::Roll {
            self.pose.tail_up = self.pose.tail_up.max(-0.35);
            self.pose.tail_curl = self.pose.tail_curl.max(-0.12);
        }
    }

    pub fn eyes(&self) -> EyeMode {
        if self.act == Act::Fall {
            return EyeMode::Dizzy;
        }
        if self.meow_active && self.meow_level() > 0.3 {
            return EyeMode::Happy;
        }
        match self.act {
            Act::Sleep => {
                if self.t > 0.8 {
                    EyeMode::Closed
                } else {
                    EyeMode::Open
                }
            }
            Act::Purr | Act::Meow => EyeMode::Happy,
            Act::Fall => EyeMode::Dizzy,
            Act::Wake => {
                if self.t < 0.55 {
                    EyeMode::Closed
                } else {
                    EyeMode::Open
                }
            }
            Act::Stretch => {
                if self.t > 0.35 && self.t < 0.95 {
                    EyeMode::Closed
                } else {
                    EyeMode::Open
                }
            }
            _ => EyeMode::Open,
        }
    }

    pub fn spin(&self) -> f32 {
        match self.act {
            Act::Purr => smooth(self.t / 2.0) * 2.0 * PI,
            Act::Fall => smooth(self.t / 0.8) * 4.0 * PI,
            _ => 0.0,
        }
    }

    fn view_side(&self) -> f32 {
        if self.heading.cos() <= 0.0 {
            1.0
        } else {
            -1.0
        }
    }

    fn foot(p: f32, amp: f32, lift: f32) -> [f32; 3] {
        let p = frac(p);
        if p < 0.55 {
            [amp * (1.0 - 2.0 * p / 0.55), 0.0, 0.0]
        } else {
            let q = (p - 0.55) / 0.45;
            [amp * (-1.0 + 2.0 * smooth(q)), 0.0, lift * (PI * q).sin()]
        }
    }

    fn target(&self) -> Pose {
        let mut p = Pose::default();
        let breathe = (self.time * 2.4).sin();
        match self.act {
            Act::Idle | Act::Purr | Act::Meow | Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                p.head[2] += breathe * 0.7;
                p.chest[2] += breathe * 0.4;
                p.tail_up += (self.time * 1.7).sin() * 0.14;
                p.tail_curl += (self.time * 1.7 - 0.9).sin() * 0.1;
                p.tail_side = (self.time * 1.1).sin() * 0.3;
            }
            Act::Walk => self.walk(&mut p),
            Act::Run => self.run(&mut p),
            Act::Sit => self.sit(&mut p),
            Act::Loading => {
                self.sit(&mut p);
                p.head_roll = (self.time * 2.6).sin() * 0.2;
                p.head[1] = -(self.time * 2.6).sin() * 2.5;
            }
            Act::Sleep => {
                if self.t < 0.45 {
                    self.sit(&mut p);
                } else {
                    self.loaf(&mut p);
                }
            }
            Act::Wake => {
                if self.t < 0.12 {
                    self.loaf(&mut p);
                } else if self.t < 0.65 {
                    Self::bow(&mut p);
                }
            }
            Act::Stretch => {
                if self.t < 1.1 {
                    Self::bow(&mut p);
                    p.tail_up += (self.time * 6.0).sin() * 0.1;
                }
            }
            Act::Drag => {
                Self::bow(&mut p);
                if self.gait > 0.05 {
                    let mut r = Pose::default();
                    self.run(&mut r);
                    p.hl = r.hl;
                    p.hr = r.hr;
                }
                p.hip = [-13.0, 0.0, 35.0];
                p.chest = [15.0, 0.0, 24.0];
                p.head = [25.0, 0.0, 41.0];
                p.fl = [32.0, 5.0, 7.0];
                p.fr = [32.0, -5.0, 7.0];
            }
            Act::Roll => {
                p.hip = [-6.0, 0.0, 21.0];
                p.chest = [6.0, 0.0, 23.0];
                p.head = [9.0, 0.0, 27.0];
                p.hip_r = 18.5;
                p.chest_r = 18.0;
                p.fl = [12.0, 5.0, 11.0];
                p.fr = [12.0, -5.0, 11.0];
                p.hl = [3.0, 7.0, 7.0];
                p.hr = [3.0, -7.0, 7.0];
                p.head_pitch = -0.7;
                p.ear_back = 0.8;
                p.tuck = 1.0;
                p.tail_base = [-13.0, 0.0, -4.0];
                p.tail_up = -1.2;
                p.tail_curl = 0.62;
                p.roll_y = self.roll_angle;
            }
            Act::Fall => {
                p.tail_up = 0.5;
                if self.t < 0.8 {
                    self.run(&mut p);
                    p.head[2] += 4.0;
                } else if self.t < 2.15 {
                    let k = (self.time * 9.0).sin() * 1.5;
                    p.roll_x = PI * 0.9;
                    p.lift = 2.0;
                    p.hip = [-16.0, 0.0, 33.0];
                    p.chest = [12.0, 0.0, 34.0];
                    p.head = [34.0, 0.0, 37.0];
                    p.head_pitch = -0.85;
                    p.head_yaw = 0.35 * self.view_side();
                    p.fl = [14.0 + k, 8.0, 1.0];
                    p.fr = [10.0 - k, -8.0, 1.0];
                    p.hl = [-20.0 - k, 8.0, 1.0];
                    p.hr = [-16.0 + k, -8.0, 1.0];
                    p.tail_up = 0.0;
                    p.tail_curl = 0.02;
                } else {
                    self.loaf(&mut p);
                    p.head[2] += 8.0;
                }
            }
        }

        match self.act {
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                let both = self.act == Act::BothPaws;
                let hit = if both { 0.26 } else { 0.07 };
                if self.t < hit {
                    let up = [25.0, 0.0, 32.0];
                    p.squash = 0.07;
                    if both {
                        // Website pawBoth: crouch, then both front paws rise beside the head.
                        if self.t < 0.06 {
                            p.chest[2] -= 2.0;
                            p.head[2] -= 3.0;
                            p.fl = [16.0, 8.0, 8.0];
                            p.fr = [16.0, -8.0, 8.0];
                        } else {
                            let u = smooth(((self.t - 0.06) / 0.10).clamp(0.0, 1.0));
                            p.lift = 2.0 * u;
                            p.chest = [6.0, 0.0, 32.0 + 8.0 * u];
                            p.head = [14.0, 0.0, 54.0 + 6.0 * u];
                            p.head_pitch = 0.04;
                            p.fl = [-2.0, 8.0 + 32.0 * u, 6.0 + 46.0 * u];
                            p.fr = [-2.0, -(8.0 + 32.0 * u), 6.0 + 46.0 * u];
                            p.tail_up = 1.25;
                        }
                    } else {
                        p.chest[2] += 4.0;
                        p.head[0] -= 2.0;
                        p.head[2] += 4.0;
                        if self.act == Act::LeftPaw {
                            p.fl = [up[0], 7.0, up[2]];
                        } else {
                            p.fr = [up[0], -7.0, up[2]];
                        }
                    }
                } else if self.t < if both { 0.38 } else { 0.3 } {
                    p.chest = [16.0, 0.0, 26.0];
                    p.head = [28.0, 0.0, 45.0];
                    p.head_pitch = 0.05;
                    if both || self.act == Act::LeftPaw {
                        p.fl = [32.0, 4.0, 5.0];
                    }
                    if both || self.act == Act::RightPaw {
                        p.fr = [32.0, -4.0, 5.0];
                    }
                    p.tail_up = 1.5;
                    p.squash = if both { -0.12 } else { -0.07 };
                }
            }
            Act::Meow => {
                let v = meow_envelope((self.t / MEOW_DUR).clamp(0.0, 1.0));
                Self::apply_meow(&mut p, v, 1.0, self.t);
            }
            Act::Purr => {
                p.head[1] = (self.time * 40.0).sin() * 0.5;
                p.hip[1] = -(self.time * 40.0).sin() * 0.5;
                p.head_pitch = 0.22;
                let f = self.phase;
                let f0 = Self::foot(f, 3.0, 4.0);
                let f1 = Self::foot(f + 0.5, 3.0, 4.0);
                for i in 0..3 {
                    p.fl[i] += f0[i];
                    p.hr[i] += f0[i];
                    p.fr[i] += f1[i];
                    p.hl[i] += f1[i];
                }
            }
            _ => {}
        }

        if self.meow_active && self.act != Act::Meow && self.act != Act::Fall {
            let v = meow_envelope(self.meow_t.clamp(0.0, 1.0));
            Self::apply_meow(&mut p, v, self.meow_loud, self.meow_clock);
        }

        let look = wrap_angle(-PI / 2.0 - self.heading);
        let vs = self.view_side();
        match self.act {
            Act::Sit | Act::Loading | Act::Sleep => {
                p.head_yaw = look.clamp(-0.5, 0.5);
                p.tail_side *= vs;
                p.tail_side_curl *= vs;
            }
            Act::Idle => p.head_yaw = look.clamp(-0.25, 0.25),
            _ => {}
        }
        if matches!(self.act, Act::Idle | Act::Sit | Act::Walk | Act::Loading) {
            if self.time > self.blink_at {
                p.eye_open = 0.0;
            }
            if self.time > self.twitch_at {
                p.ear_back += 0.3;
            }
        }
        p
    }

    fn apply_meow(p: &mut Pose, v: f32, loud: f32, clock: f32) {
        let amp = v * (0.6 + 0.4 * loud);
        let m = clamp01(v);
        let vib = v.max(0.0) * loud;
        p.head_pitch += 0.33 * amp;
        p.head[2] += 4.5 * amp;
        p.ear_back += 0.35 * amp;
        p.mouth = p.mouth.max(m * (0.62 + 0.38 * loud) * (1.0 + 0.07 * (clock * 41.0).sin()));
        p.head[1] += 0.5 * vib * (clock * 67.0).sin();
    }

    fn walk(&self, p: &mut Pose) {
        let a = 11.0;
        let w = self.phase * 2.0 * PI;
        let f_fl = Self::foot(self.phase, a, 8.0);
        let f_hr = Self::foot(self.phase + 0.08, a, 7.0);
        let f_fr = Self::foot(self.phase + 0.5, a, 8.0);
        let f_hl = Self::foot(self.phase + 0.58, a, 7.0);
        for i in 0..3 {
            p.fl[i] += f_fl[i];
            p.hr[i] += f_hr[i];
            p.fr[i] += f_fr[i];
            p.hl[i] += f_hl[i];
        }
        let bob = (w * 2.0).sin() * 1.6;
        p.hip[2] += bob;
        p.chest[2] -= bob * 0.6;
        p.head[2] -= bob * 0.5;
        p.head[0] += (w * 2.0 + 0.6).sin() * 0.9;
        p.hip[1] = w.sin() * 1.2;
        p.chest[1] = -w.sin() * 1.0;
        p.tail_up = 0.95 + w.sin() * 0.07;
        p.tail_side = w.sin() * 0.32;
        p.tail_curl = 0.15;
        p.squash = (w * 2.0 + 0.5).sin() * 0.022;
        p.head_roll = w.sin() * 0.045;
    }

    fn run(&self, p: &mut Pose) {
        let w = self.phase * 2.0 * PI;
        let (s, c) = w.sin_cos();
        p.hip = [-18.0 - s * 4.0, 0.0, 29.0 + c * 4.0];
        p.chest = [12.0 + s * 4.0, 0.0, 30.0 - c * 3.0];
        p.head = [27.0 + s * 3.0, 0.0, 50.0 - c * 2.5];
        p.lift = s.max(0.0) * 7.0;
        p.fl = [14.0 + s * 20.0, 6.0, 5.0 + c.max(0.0) * 9.0];
        p.fr = [
            14.0 + (w - 0.5).sin() * 20.0,
            -6.0,
            5.0 + (w - 0.5).cos().max(0.0) * 9.0,
        ];
        p.hl = [-17.0 - s * 19.0, 6.5, 5.0 + (-c).max(0.0) * 7.0];
        p.hr = [
            -17.0 - (w - 0.4).sin() * 19.0,
            -6.5,
            5.0 + (-(w - 0.4).cos()).max(0.0) * 7.0,
        ];
        p.tail_up = 0.5 + c * 0.25;
        p.tail_curl = 0.05 + s * 0.07;
        p.ear_back = 0.35;
        p.hip_r = 13.5;
        p.chest_r = 12.5;
    }

    fn sit(&self, p: &mut Pose) {
        let b = (self.time * 2.1).sin();
        p.hip = [-8.0, 0.0, 17.0];
        p.chest = [4.0, 0.0, 38.0 + b * 0.5];
        p.head = [9.0, 0.0, 63.0 + b * 0.8];
        p.hip_r = 18.5 + b * 0.2;
        p.chest_r = 14.5;
        p.fl = [12.0, 5.0, 5.0];
        p.fr = [12.0, -5.0, 5.0];
        p.hl = [5.0, 11.0, 5.0];
        p.hr = [5.0, -11.0, 5.0];
        p.tail_base = [-13.0, 0.0, -10.0];
        p.tail_up = -0.1;
        p.tail_curl = 0.07 + (self.time * 1.3).sin().max(0.0) * 0.09;
        p.tail_side = 0.85 + (self.time * 0.9).sin() * 0.12;
        p.tail_side_curl = 0.25 + (self.time * 0.9 - 0.8).sin() * 0.07;
    }

    fn loaf(&self, p: &mut Pose) {
        let b = (self.time * 1.6).sin();
        p.hip = [-12.0, 0.0, 15.0 + b * 0.5];
        p.chest = [6.0, 0.0, 14.0];
        p.head = [17.0, 3.0, 20.0 + b * 0.5];
        p.hip_r = 16.0 + b * 0.5;
        p.chest_r = 14.0;
        p.fl = [14.0, 7.0, 5.0];
        p.fr = [14.0, -7.0, 5.0];
        p.hl = [-6.0, 11.0, 5.0];
        p.hr = [-6.0, -11.0, 5.0];
        p.head_pitch = 0.1;
        p.head_roll = 0.13;
        p.tail_base = [-13.0, 0.0, -9.0];
        p.tail_up = 0.0;
        p.tail_curl = 0.0;
        p.tail_side = 1.0;
        p.tail_side_curl = 0.42;
    }

    fn bow(p: &mut Pose) {
        p.hip = [-14.0, 0.0, 37.0];
        p.chest = [15.0, 0.0, 19.0];
        p.head = [24.0, 0.0, 34.0];
        p.head_pitch = 0.2;
        p.fl = [35.0, 6.0, 5.0];
        p.fr = [35.0, -6.0, 5.0];
        p.tail_up = 1.2;
        p.tail_curl = 0.1;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Prim {
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub sh: [f32; 4],
    pub up: [f32; 4],
    pub info: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Uniforms {
    pub view: [f32; 4],
    pub head_c: [f32; 4],
    pub head_f: [f32; 4],
    pub head_l: [f32; 4],
    pub head_u: [f32; 4],
    pub fur: [f32; 4],
    pub fur2: [f32; 4],
    pub eye: [f32; 4],
    pub pupil: [f32; 4],
    pub outline: [f32; 4],
    pub line: [f32; 4],
    pub inner: [f32; 4],
    pub acc: [f32; 4],
    pub p1: [f32; 4],
    pub p2: [f32; 4],
    pub p3: [f32; 4],
}

#[derive(Clone, Copy)]
#[repr(u8)]
enum Part {
    Body = 0,
    Neck = 1,
    Head = 2,
    Foreleg = 3,
    Forelow = 4,
    Hindleg = 5,
    Hindlow = 6,
    Paw = 7,
    Ear = 8,
    Tail = 9,
    Acc = 10,
    White = 11,
    Muzzle = 12,
    Bell = 13,
}

pub struct RigFrame {
    pub prims: Vec<Prim>,
    pub u: Uniforms,
    pub paw: Vec2,
    pub bones: Vec<Vec<Vec2>>,
}

#[inline]
pub fn project_ground(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y * CAM_S)
}

pub fn build_rig(
    pose: Pose,
    s: &Style,
    heading: f32,
    eyes: EyeMode,
    spinner: f32,
    time: f32,
    shadow: f32,
) -> RigFrame {
    let mut prims = Vec::with_capacity(48);
    let mut bones = Vec::with_capacity(8);
    let (sh, ch) = heading.sin_cos();
    let (sx, cx) = pose.roll_x.sin_cos();
    let (sy, cy) = pose.roll_y.sin_cos();
    let pivot = 23.0_f32;
    let rolling = pose.roll_x.abs() > 0.01 || pose.roll_y.abs() > 0.01;

    let rot = |v: Vec3| -> Vec3 {
        if !rolling {
            return v;
        }
        let a = Vec3::new(v.x * cy + v.z * sy, v.y, -v.x * sy + v.z * cy);
        Vec3::new(a.x, a.y * cx - a.z * sx, a.y * sx + a.z * cx)
    };
    let world = |p: Vec3| -> Vec3 {
        let mut q = p;
        q.z -= pivot;
        q = rot(q);
        q.z += pivot;
        q.x *= 1.0 - pose.squash * 0.5;
        q.y *= 1.0 - pose.squash * 0.5;
        q.z = q.z * (1.0 + pose.squash) + pose.lift;
        Vec3::new(q.x * ch - q.y * sh, q.x * sh + q.y * ch, q.z)
    };
    let view_dir = |d: Vec3| -> Vec3 {
        let q = rot(d);
        let w = Vec3::new(q.x * ch - q.y * sh, q.x * sh + q.y * ch, q.z);
        Vec3::new(w.x, w.y * CAM_S + w.z * CAM_C, -w.y * CAM_C + w.z * CAM_S)
    };
    let proj = |w: Vec3| -> Vec3 {
        Vec3::new(
            w.x + ORIGIN_U.x,
            w.y * CAM_S + w.z * CAM_C + ORIGIN_U.y,
            -w.y * CAM_C + w.z * CAM_S,
        )
    };
    let ground = |w: Vec3| -> Vec2 {
        Vec2::new(
            w.x + w.z * 0.24 + ORIGIN_U.x,
            (w.y - w.z * 0.02) * CAM_S + ORIGIN_U.y - 1.0,
        )
    };
    let flat = |p: Vec3| -> Vec2 { proj(world(p)).truncate() };

    let mut add = |a: Vec3, ra: f32, b: Vec3, rb: f32, part: Part, k: f32, up: Vec3, t0: f32, t1: f32| {
        let wa = world(a);
        let wb = world(b);
        let pa = proj(wa);
        let pb = proj(wb);
        let ga = ground(wa);
        let gb = ground(wb);
        let u = view_dir(up);
        prims.push(Prim {
            a: [pa.x, pa.y, pa.z, ra],
            b: [pb.x, pb.y, pb.z, rb],
            sh: [ga.x, ga.y, gb.x, gb.y],
            up: [u.x, u.y, u.z, k],
            info: [part as u8 as f32, t0, t1, 1.0],
        });
    };

    let hip = Vec3::from_array(pose.hip);
    let chest = Vec3::from_array(pose.chest);
    let head = Vec3::from_array(pose.head);
    let fl = Vec3::from_array(pose.fl);
    let fr = Vec3::from_array(pose.fr);
    let hl = Vec3::from_array(pose.hl);
    let hr = Vec3::from_array(pose.hr);
    let tail_base = Vec3::from_array(pose.tail_base);
    let up_z = Vec3::Z;

    // Torso
    let axis = (chest - hip).normalize();
    let dorsal = (Vec3::new(-axis.z, 0.0, axis.x) + Vec3::new(0.0, 0.0, 0.001)).normalize();
    let hr_rad = pose.hip_r * s.chub;
    let cr_rad = pose.chest_r * s.chub;
    add(hip, hr_rad, chest, cr_rad, Part::Body, 0.0, dorsal, 0.0, 1.0);

    // Head frame
    let (syaw, cyaw) = pose.head_yaw.sin_cos();
    let (sp, cp) = pose.head_pitch.sin_cos();
    let (sr, cr2) = pose.head_roll.sin_cos();
    let f_dir = Vec3::new(cyaw * cp, syaw * cp, sp);
    let l0 = Vec3::new(-syaw, cyaw, 0.0);
    let u0 = f_dir.cross(l0);
    let l_dir = l0 * cr2 + u0 * sr;
    let u_dir = u0 * cr2 - l0 * sr;
    let hs = s.head * 1.1;
    let hpt = |f: f32, l: f32, u: f32| -> Vec3 { head + (f_dir * f + l_dir * l + u_dir * u) * hs };

    let neck_end = chest.lerp(head, 0.6);
    add(chest, cr_rad * 0.92, neck_end, 13.0 * hs, Part::Neck, 9.0, dorsal, 0.0, 1.0);
    let r_head = 19.0 * hs;
    add(hpt(-1.5, 0.0, 2.0), 18.0 * hs, hpt(3.0, 0.0, -3.0), 16.0 * hs, Part::Head, 8.0, u_dir, 0.0, 1.0);
    if s.animal == Animal::Fox || s.animal == Animal::Dog {
        add(
            hpt(8.0, 0.0, -6.0),
            10.0 * hs,
            hpt(if s.animal == Animal::Fox { 23.0 } else { 19.0 }, 0.0, -7.0),
            (if s.animal == Animal::Fox { 3.2 } else { 7.0 }) * hs,
            Part::Muzzle,
            5.0,
            u_dir,
            0.0,
            1.0,
        );
    }
    if s.animal == Animal::Bear {
        add(hpt(8.0, 0.0, -6.0), 9.0 * hs, hpt(15.0, 0.0, -6.0), 7.0 * hs, Part::Muzzle, 3.0, u_dir, 0.0, 1.0);
    }

    // Ears
    let e = s.ears;
    let back = pose.ear_back;
    for side in [1.0_f32, -1.0] {
        match s.animal {
            Animal::Bunny => {
                let flop = 0.12 + back * 0.7;
                let mid = hpt(-3.0 - 18.0 * flop, side * 9.0, 12.0 + 22.0 * e);
                let tip = hpt(-4.0 - 46.0 * flop, side * (11.0 + 6.0 * flop), 10.0 + 46.0 * e * (1.0 - flop * 0.5));
                add(hpt(-1.0, side * 7.0, 11.0), 5.0, mid, 6.2, Part::Ear, 4.0, f_dir, 0.0, 0.5);
                add(mid, 6.2, tip, 3.4, Part::Ear, 2.0, f_dir, 0.5, 1.0);
            }
            Animal::Bear => {
                add(hpt(-2.0, side * 12.0, 12.0), 7.0 * e, hpt(-3.0 - 4.0 * back, side * 14.0, 17.0), 7.0 * e, Part::Ear, 2.0, f_dir, 0.0, 1.0);
            }
            Animal::Dog => {
                let mid = hpt(-3.0 - 6.0 * back, side * 20.0, 6.0);
                add(hpt(-2.0, side * 13.0, 12.0), 6.0, mid, 7.5 * e, Part::Ear, 3.0, f_dir, 0.0, 0.5);
                add(mid, 7.5 * e, hpt(-2.0 - 12.0 * back, side * 21.0, 6.0 - 15.0 * e), 6.0 * e, Part::Ear, 2.0, f_dir, 0.5, 1.0);
            }
            _ => {
                let tall = (24.0 - 6.0 * back) * e * (1.0 - pose.tuck * 0.55);
                let mid = hpt(-2.5 - 4.0 * back, side * (11.0 + 2.0 * back), 9.0 + tall * 0.5);
                let tip = hpt(-4.0 - 11.0 * back, side * (13.0 + 6.0 * back), 9.0 + tall);
                add(hpt(-2.0, side * 9.0, 7.0), 10.5, mid, 6.9, Part::Ear, 6.0, f_dir, 0.0, 0.5);
                add(mid, 6.9, tip, 1.5 + pose.tuck * 3.0, Part::Ear, 5.0, f_dir, 0.5, 1.0);
            }
        }
    }

    // Legs
    let mut leg = |root: Vec3, paw: Vec3, front: bool| {
        let bend = if front { -2.0 } else { 4.0 };
        let knee = root.lerp(paw, 0.52) + Vec3::new(bend, 0.0, 0.0);
        let foot = paw + Vec3::new(3.2, 0.0, 0.0);
        add(
            root,
            if front { 8.0 } else { 9.4 },
            knee,
            6.7,
            if front { Part::Foreleg } else { Part::Hindleg },
            6.0,
            up_z,
            0.0,
            0.5,
        );
        add(
            knee,
            6.7,
            paw,
            6.0,
            if front { Part::Forelow } else { Part::Hindlow },
            4.0,
            up_z,
            0.5,
            1.0,
        );
        add(paw, 6.2, foot, 6.0, Part::Paw, 2.0, up_z, 0.0, 1.0);
        bones.push(vec![flat(root), flat(knee), flat(paw), flat(foot)]);
    };
    leg(chest + Vec3::new(0.0, 6.0, -3.0), fl, true);
    leg(chest + Vec3::new(0.0, -6.0, -3.0), fr, true);
    leg(hip + Vec3::new(-1.0, 7.0, -3.0), hl, false);
    leg(hip + Vec3::new(-1.0, -7.0, -3.0), hr, false);

    // Tail
    let mut tp = hip + tail_base;
    let mut el = pose.tail_up;
    let mut sd = pose.tail_side;
    let mut tail_bones = vec![flat(hip), flat(tp)];
    if matches!(s.animal, Animal::Bunny | Animal::Bear) {
        let n = hip + Vec3::new(-hr_rad * 0.95, 0.0, 4.0);
        add(
            n,
            7.0 * s.tail,
            n + Vec3::new(-1.0, 0.0, 1.0),
            7.0 * s.tail,
            if s.animal == Animal::Bunny { Part::White } else { Part::Tail },
            1.0,
            up_z,
            0.0,
            1.0,
        );
    } else {
        let n = 18;
        let seg = 60.0 * s.tail * (1.0 - pose.tuck * 0.55) / n as f32;
        let rad = |t: f32| -> f32 {
            let thin = 5.2 - 2.2 * t;
            thin + (s.fluff - 1.0) * 4.2 * (PI * (0.12 + t * 0.86).min(1.0)).sin() + if t == 0.0 { 0.8 } else { 0.0 }
        };
        for i in 0..n {
            let dir = Vec3::new(-el.cos() * sd.cos(), el.cos() * sd.sin(), el.sin());
            let mut q = tp + dir * seg;
            if !rolling {
                q.z = q.z.max(4.5);
            }
            let t0 = i as f32 / n as f32;
            let t1 = (i + 1) as f32 / n as f32;
            add(tp, rad(t0), q, rad(t1), Part::Tail, if i == 0 { 7.0 } else { 1.5 }, Vec3::new(-1.0, 0.0, 0.0), t0, t1);
            tp = q;
            tail_bones.push(flat(q));
            let w = i as f32 / (n - 1) as f32;
            let share = 7.0 / n as f32 * (0.55 + 0.9 * w);
            el += pose.tail_curl * 1.16 * share;
            sd += pose.tail_side_curl * share;
        }
    }

    // Accessories
    match s.accessory {
        Accessory::None => {}
        Accessory::Collar | Accessory::Bow => {
            let n = chest.lerp(head, 0.42);
            let f = (head - chest).normalize();
            let fw = (Vec3::new(f.z, 0.0, -f.x) + Vec3::new(0.001, 0.0, 0.0)).normalize();
            let r = 12.6 * s.chub.max(hs);
            let mut prev = n + fw * r * 0.9;
            for i in 1..=10 {
                let a = i as f32 / 10.0 * 2.0 * PI;
                let q = n + (fw * a.cos() * 0.9 + Vec3::Y * a.sin()) * r;
                add(prev, 2.6, q, 2.6, Part::Acc, 0.0, up_z, 0.0, 1.0);
                prev = q;
            }
            let c = n + fw * (r + 2.5) - f;
            if s.accessory == Accessory::Collar {
                add(c - f * 2.5, 4.0, c - f * 3.0, 4.0, Part::Bell, 0.0, up_z, 0.0, 1.0);
            } else {
                for y in [1.0_f32, -1.0] {
                    add(c + Vec3::new(0.0, y, 0.0), 1.6, c + Vec3::new(0.0, y * 8.5, 0.0) + f * 0.5, 5.0, Part::Acc, 0.0, up_z, 0.0, 1.0);
                }
                add(c + fw * 2.0, 2.6, c + fw * 2.0, 2.5, Part::White, 0.0, up_z, 0.0, 1.0);
            }
        }
        Accessory::Santa => {
            let tilt = (time * 2.0).sin() * 2.0;
            let mut prev = hpt(1.0, 12.5, 14.5);
            for i in 1..=10 {
                let a = i as f32 / 10.0 * 2.0 * PI;
                let q = hpt(1.0 + 10.0 * -a.sin(), 12.5 * a.cos(), 14.5);
                add(prev, 3.6, q, 3.6, Part::White, 0.0, up_z, 0.0, 1.0);
                prev = q;
            }
            add(hpt(0.0, 0.0, 17.0), 11.5, hpt(-5.0, 4.0, 33.0), 5.5, Part::Acc, 0.0, up_z, 0.0, 1.0);
            add(hpt(-5.0, 4.0, 33.0), 5.5, hpt(-12.0, 14.0 + tilt, 34.0), 2.6, Part::Acc, 1.0, up_z, 0.0, 1.0);
            add(hpt(-13.0, 18.0 + tilt, 30.0), 4.8, hpt(-13.0, 18.0 + tilt, 30.1), 4.8, Part::White, 0.0, up_z, 0.0, 1.0);
        }
    }

    let hc = proj(world(hpt(1.2, 0.0, 0.0)));
    let fur_c = hex_to_rgba(&s.fur);
    let lum = fur_c[0] * 0.3 + fur_c[1] * 0.59 + fur_c[2] * 0.11;
    let line = if lum < 0.25 {
        [
            fur_c[0] + (1.0 - fur_c[0]) * 0.26,
            fur_c[1] + (1.0 - fur_c[1]) * 0.26,
            fur_c[2] + (1.0 - fur_c[2]) * 0.26,
            1.0,
        ]
    } else {
        [fur_c[0] * 0.72, fur_c[1] * 0.72, fur_c[2] * 0.72, 1.0]
    };

    let vf = view_dir(f_dir);
    let vl = view_dir(l_dir);
    let vu = view_dir(u_dir);

    let u = Uniforms {
        view: [1.0, 220.0, prims.len() as f32, time],
        head_c: [hc.x, hc.y, hc.z, r_head],
        head_f: [vf.x, vf.y, vf.z, 0.0],
        head_l: [vl.x, vl.y, vl.z, 0.0],
        head_u: [vu.x, vu.y, vu.z, 0.0],
        fur: fur_c,
        fur2: hex_to_rgba(&s.fur2),
        eye: hex_to_rgba(&s.eye),
        pupil: hex_to_rgba(&s.pupil),
        outline: hex_to_rgba(&s.outline),
        line,
        inner: hex_to_rgba(&s.inner),
        acc: hex_to_rgba(&s.accessory_color),
        p1: [s.pattern as u8 as f32, 3.4 * s.outline_width, eyes as u8 as f32, pose.eye_open],
        p2: [pose.mouth, spinner, if s.nose { 1.0 } else { 0.0 }, s.eye_size],
        p3: [0.17 * shadow, s.pupil_size, s.animal.index() as f32, if s.accessory == Accessory::Collar { 1.0 } else { 0.0 }],
    };

    let lead = clamp01((fr.x - fl.x) / 12.0 + 0.5);
    let paw = flat(fl.lerp(fr, lead) + Vec3::new(5.0, 0.0, -4.0));
    bones.push(tail_bones);
    bones.push(vec![flat(hip), flat(hip.lerp(chest, 0.5)), flat(chest), flat(neck_end), flat(head)]);
    bones.push(vec![flat(head), flat(hpt(-2.0, 9.0, 14.0)), flat(hpt(-4.0, 13.0, 36.0))]);
    bones.push(vec![flat(head), flat(hpt(-2.0, -9.0, 14.0)), flat(hpt(-4.0, -13.0, 36.0))]);

    RigFrame { prims, u, paw, bones }
}
