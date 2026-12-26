use crate::model::rand_f64;
use crate::pose::{Act, Animator, project_ground, wrap_angle};
use glam::Vec2;
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, Default)]
pub struct MouseSample {
    pub p: Vec2,
    pub left: bool,
    pub right: bool,
    pub other: bool,
    pub left_clicks: i32,
    pub right_clicks: i32,
    pub other_clicks: i32,
    pub scroll: f64,
    pub volume: Option<f32>,
    pub busy: bool,
    pub small: bool,
    pub park: bool,
    pub rest: bool,
}

pub struct Follower {
    pub anim: Animator,
    pub pos: Vec2,
    pub size: f64,
    pub allow_sleep: bool,
    pub shrink: f64,
    pub idle: f64,
    pub gap: f64,
    pub cue: Option<Act>,
    pub meow_cue: Option<f32>,
    pub run_speed: f64,
    last: Option<Vec2>,
    trail: Option<Vec2>,
    wanted: f32,
    scroll_idle: f64,
    reversals: Vec<(f64, f64)>,
    dir_x: f64,
    run_x: f64,
    run_start: f64,
    clock: f64,
    cooldown: f64,
    next_stretch: f64,
    chase: f64,
}

impl Default for Follower {
    fn default() -> Self {
        Self {
            anim: Animator::default(),
            pos: Vec2::new(400.0, 400.0),
            size: 1.0,
            allow_sleep: true,
            shrink: 1.0,
            idle: 0.0,
            gap: 0.0,
            cue: None,
            meow_cue: None,
            last: None,
            trail: None,
            wanted: -2.3,
            scroll_idle: 9.0,
            reversals: Vec::new(),
            dir_x: 0.0,
            run_x: 0.0,
            run_start: 0.0,
            clock: 0.0,
            cooldown: 0.0,
            next_stretch: 14.0,
            chase: -1.0,
            run_speed: 1.0,
        }
    }
}

impl Follower {
    pub fn jump(&mut self, p: Vec2) {
        self.pos = p;
        self.last = Some(p);
        self.trail = None;
    }

    pub fn step(&mut self, dt: f64, m: MouseSample) {
        self.clock += dt;
        self.cooldown -= dt;
        self.cue = None;
        self.meow_cue = None;
        let from = self.last.unwrap_or(m.p);
        self.last = Some(m.p);
        let dx = (m.p.x - from.x) as f64;
        let dy = (m.p.y - from.y) as f64;
        let moved = dx.hypot(dy);
        let was_idle = self.idle;
        if moved > 0.5 || m.left_clicks + m.right_clicks + m.other_clicks > 0 || m.scroll != 0.0 {
            self.idle = 0.0;
        } else {
            self.idle += dt;
        }
        if self.idle < was_idle {
            self.next_stretch = rand_f64(12.0, 17.0);
        }
        let target_shrink = if m.small { 0.62 } else { 1.0 };
        self.shrink += (target_shrink - self.shrink) * (1.0 - (-12.0 * dt).exp());
        let k = self.size * self.shrink;
        let mut act = self.anim.act;

        if dx != 0.0 {
            if dx * self.dir_x < 0.0 {
                if self.run_x.abs() > 14.0 && self.clock - self.run_start < 0.6 {
                    let speed = self.run_x.abs() / (self.clock - self.run_start).max(0.01);
                    self.reversals.push((self.clock, speed));
                }
                self.run_x = 0.0;
                self.run_start = self.clock;
            }
            if self.run_x == 0.0 {
                self.run_start = self.clock - dt;
            }
            self.run_x += dx;
            self.dir_x = dx;
        }
        self.reversals.retain(|(at, _)| self.clock - *at <= 1.3);
        let mut shake = None;
        if self.reversals.len() >= 5 && self.cooldown <= 0.0 && !m.left {
            let v: f64 = self.reversals.iter().map(|x| x.1).sum::<f64>() / self.reversals.len() as f64;
            shake = Some(if v > 1100.0 { Act::Fall } else { Act::Purr });
            self.reversals.clear();
            self.cooldown = 3.0;
        }

        let reach = 33.0_f32;
        let paw = |h: f32| -> (f64, f64) {
            let g = project_ground(h.cos() * reach, h.sin() * reach);
            (g.x as f64 * k, g.y as f64 * k - 1.0)
        };
        let to_x = m.p.x as f64 - self.pos.x as f64;
        let to_y = m.p.y as f64 - self.pos.y as f64;
        let dist = to_x.hypot(to_y);
        let tail = self.trail.unwrap_or(m.p);
        let px = (m.p.x - tail.x) as f64;
        let py = (m.p.y - tail.y) as f64;
        let leash = px.hypot(py);
        let reach_leash = 12.0 * k;
        self.trail = Some(tail);
        if leash > reach_leash {
            self.trail = Some(Vec2::new(
                m.p.x - (px / leash * reach_leash) as f32,
                m.p.y - (py / leash * reach_leash) as f32,
            ));
        }
        if dist > 36.0 * k {
            // Still catching up: face the pointer, not the latest mouse wiggle.
            self.wanted = ((to_y as f32) / 0.62).atan2(to_x as f32);
        } else if leash > reach_leash {
            self.wanted = (py as f32 / 0.62).atan2(px as f32);
        } else if self.idle > 0.35 && !m.left && act != Act::Fall && act != Act::Purr && act != Act::BothPaws {
            self.wanted = if self.wanted.cos() <= 0.0 { -2.35 } else { -0.8 };
        }
        let shaking = act == Act::Fall || act == Act::Purr;
        let locked = (shaking && !self.anim.finished()) || shake.is_some();
        if shaking && self.anim.finished() && self.chase < 0.0 {
            self.chase = 0.0;
        }
        if self.chase >= 0.0 {
            self.chase += dt;
            if dist < 28.0 {
                self.chase = -1.0;
            }
        }
        let jogging = self.chase >= 0.0 && self.chase < 0.7;
        if !locked {
            let mut turn = wrap_angle(self.wanted - self.anim.heading);
            if turn.abs() > 2.2 && self.wanted.sin() < 0.4 && (self.anim.heading + turn / 2.0).sin() > 0.1 {
                turn -= if turn > 0.0 { 2.0 * PI } else { -2.0 * PI };
            }
            let max_turn = dt as f32 * 15.0;
            let step_turn = (turn * (1.0 - (-18.0 * dt as f32).exp())).clamp(-max_turn, max_turn);
            self.anim.heading = wrap_angle(self.anim.heading + step_turn);
        }

        let (qx, qy) = if m.park { (0.0, 0.0) } else { paw(self.anim.heading) };
        let ex = m.p.x as f64 - qx - self.pos.x as f64;
        let ey = m.p.y as f64 - qy - self.pos.y as f64;
        let err = ex.hypot(ey);
        self.gap = dist;
        let mut speed = 0.0;
        if !locked {
            let pace = self.run_speed.clamp(0.5, 1.8);
            let rate = if m.left || m.right {
                22.0
            } else if jogging {
                4.0
            } else {
                11.0
            } * pace;
            let f = 1.0 - (-rate * dt).exp();
            let mut step = err * f;
            let cap = if jogging {
                140.0
            } else if self.chase >= 0.0 {
                360.0
            } else {
                480.0
            } * pace;
            step = step.min(cap * k * dt);
            if err > if m.rest { 1.0 } else { 0.001 } {
                self.pos.x += (ex / err * step) as f32;
                self.pos.y += (ey / err * step) as f32;
            }
            speed = step / dt;
        }
        let unit = speed / k;

        self.anim.held = m.left || m.right || m.other;
        self.scroll_idle = if m.scroll != 0.0 { 0.0 } else { self.scroll_idle + dt };
        let holding = m.left || m.right;
        let arrived = err <= 9.0 * k;
        let moving = !arrived;

        if let Some(loud) = m.volume
            && act != Act::Fall
            && shake != Some(Act::Fall)
        {
            let loud = loud.clamp(0.0, 1.0);
            self.idle = 0.0;
            if matches!(act, Act::Sleep | Act::Wake) {
                self.anim.play(Act::Idle, false);
                act = Act::Idle;
            }
            self.anim.trigger_meow(loud);
            self.meow_cue = Some(loud);
        }

        if let Some(s) = shake {
            if s == Act::Fall {
                self.anim.heading = if self.anim.heading.cos() <= 0.0 { -2.75 } else { -0.4 };
                self.wanted = self.anim.heading;
            }
            self.anim.play(s, true);
            self.cue = Some(s);
        } else if m.left_clicks > 0 {
            self.anim.play(Act::LeftPaw, true);
            self.cue = Some(Act::LeftPaw);
        } else if m.right_clicks > 0 {
            self.anim.play(Act::RightPaw, true);
            self.cue = Some(Act::RightPaw);
        } else if m.other_clicks > 0 {
            if self.anim.act == Act::BothPaws && self.anim.t < 0.26 {
                self.anim.t = 0.26;
            } else {
                self.anim.play(Act::BothPaws, true);
            }
            self.cue = Some(Act::BothPaws);
        } else if holding {
            if matches!(act, Act::LeftPaw | Act::RightPaw) && self.anim.t < 0.28 {
            } else {
                self.anim.play(Act::Drag, false);
            }
        } else if act.duration().is_some()
            && !self.anim.finished()
            && !(moving && (act == Act::Stretch || act == Act::Wake) && dist > 70.0 * k)
        {
        } else if self.scroll_idle < 0.32 && (m.scroll.abs() > 0.0 || act == Act::Roll) {
            if act != Act::Roll {
                self.cue = Some(Act::Roll);
            }
            self.anim.play(Act::Roll, false);
        } else if moving {
            if act == Act::Sleep && self.anim.t > 3.0 && dist < 90.0 * k {
                self.anim.play(Act::Wake, false);
            } else {
                self.anim.play(
                    if !jogging && unit > if act == Act::Run { 190.0 } else { 260.0 } {
                        Act::Run
                    } else {
                        Act::Walk
                    },
                    false,
                );
            }
        } else if m.rest {
            if self.idle > 40.0 && self.allow_sleep {
                self.anim.play(Act::Sleep, false);
            } else {
                self.anim.play(Act::Sit, false);
            }
        } else if m.busy {
            self.anim.play(Act::Loading, false);
        } else if act == Act::Sleep && self.idle < 0.1 {
            self.anim.play(Act::Wake, false);
        } else if self.idle > 40.0 && self.allow_sleep {
            self.anim.play(Act::Sleep, false);
        } else if self.idle > 6.0 {
            if self.idle > self.next_stretch {
                self.next_stretch = self.idle + rand_f64(14.0, 24.0);
                self.anim.play(Act::Stretch, true);
            } else {
                self.anim.play(Act::Sit, false);
            }
        } else {
            self.anim.play(Act::Idle, false);
        }

        self.anim.gait = if self.anim.act == Act::Drag {
            if moved > 0.5 || unit > 15.0 {
                (unit / 120.0).clamp(2.2, 3.4) as f32
            } else {
                0.0
            }
        } else if self.anim.act == Act::Run {
            (unit / 120.0).clamp(2.0, 3.4) as f32
        } else {
            (unit / 55.0).clamp(1.1, 2.6) as f32
        };
        if m.scroll != 0.0 {
            let sp = (m.scroll.abs() * 1.1 + 4.0).clamp(4.0, 16.0) as f32;
            self.anim.roll_speed = sp * if m.scroll > 0.0 { -1.0 } else { 1.0 };
        }
        self.anim.step(dt as f32);
    }
}
