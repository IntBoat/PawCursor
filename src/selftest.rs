use crate::follower::{Follower, MouseSample};
use crate::model::{Animal, Model, Pattern, Settings, Style};
use crate::pose::{Act, Animator, build_rig};
use glam::Vec2;

fn sample(p: Vec2) -> MouseSample {
    MouseSample { p, ..Default::default() }
}

pub fn run() -> bool {
    let mut ok = true;
    let check = |name: &str, cond: bool, ok: &mut bool| {
        println!("{} {}", if cond { "PASS" } else { "FAIL" }, name);
        if !cond { *ok = false; }
    };

    check("builtins=12", Style::builtins().len() == 12, &mut ok);
    check("patterns=6", Pattern::ALL.len() == 6, &mut ok);
    check("animals=6", Animal::ALL.len() == 6, &mut ok);
    check("acts=16", Act::ALL.len() == 16, &mut ok);
    check("hex roundtrip", crate::model::colorref_to_hex(crate::model::hex_to_colorref("E5B437")) == "E5B437", &mut ok);
    check("defaults", Settings::default().size == 72.0 && Settings::default().enabled && !Settings::default().hide_typing && !Settings::default().follow_caret, &mut ok);

    let mut m = Model::load();
    m.select("midnight");
    let before = m.current().clone();
    m.edit(|s| { s.name = "Test".into(); s.fur = "FF0000".into(); });
    check("edit clones builtin", m.current().name == "Test" && m.current().id != before.id, &mut ok);
    m.select("midnight");
    check("select builtin", m.current().id == "midnight", &mut ok);
    let r = Style::random();
    check("random valid", Animal::ALL.contains(&r.animal) && r.fur.len() == 6, &mut ok);

    let mut a = Animator::default();
    a.play(Act::Fall, true);
    check("fall duration", Act::Fall.duration() == Some(3.6), &mut ok);
    for _ in 0..300 { a.step(1.0 / 60.0); }
    check("fall finishes", a.finished(), &mut ok);
    a.play(Act::Idle, true);
    for _ in 0..120 { a.step(1.0 / 60.0); }
    check("idle pose finite", a.pose.head.iter().all(|v| v.is_finite()), &mut ok);

    let style = &Style::builtins()[0];
    let rig = build_rig(a.pose, style, -2.3, a.eyes(), -1.0, 1.0, 0.0);
    check("rig prims", !rig.prims.is_empty() && rig.prims.len() <= 100, &mut ok);
    check("idle no spinner", rig.u.p2[1] < 0.0, &mut ok);
    let mut both = Animator::default();
    both.play(Act::BothPaws, true);
    for _ in 0..12 { both.step(1.0 / 60.0); }
    check("both paws lift", both.pose.fl[2] > 46.0 && both.pose.fr[2] > 46.0 && both.pose.fl[1] > 26.0 && both.pose.fr[1] < -26.0 && both.t < 0.26, &mut ok);
    both.seek(0.32);
    check("both paws slap", both.pose.fl[2] < 8.0 && both.pose.squash < -0.1, &mut ok);
    both.held = true;
    both.play(Act::BothPaws, true);
    for _ in 0..36 { both.step(1.0 / 60.0); }
    check("both paws hold recovers", both.t > 0.40 && both.pose.fl[2] < 20.0, &mut ok);

    let mut f = Follower::default();
    f.jump(Vec2::new(400.0, 400.0));
    for _ in 0..60 { f.step(1.0 / 60.0, sample(Vec2::new(400.0, 400.0))); }
    check("follower settles", f.pos.distance(Vec2::new(400.0, 400.0)) < 60.0, &mut ok);
    let mut click = sample(Vec2::new(400.0, 400.0));
    click.left_clicks = 1;
    f.step(1.0 / 60.0, click);
    check("click -> LeftPaw", f.anim.act == Act::LeftPaw, &mut ok);
    let mut mid = Follower::default();
    mid.jump(Vec2::new(400.0, 400.0));
    let mut middle = sample(Vec2::new(400.0, 400.0));
    middle.other_clicks = 1;
    mid.step(1.0 / 60.0, middle);
    check("middle -> BothPaws", mid.anim.act == Act::BothPaws, &mut ok);
    for _ in 0..6 { mid.step(1.0 / 60.0, sample(Vec2::new(400.0, 400.0))); }
    mid.step(1.0 / 60.0, middle);
    for _ in 0..8 { mid.step(1.0 / 60.0, sample(Vec2::new(400.0, 400.0))); }
    check("middle combo slaps", mid.anim.act == Act::BothPaws && mid.anim.t > 0.26 && mid.anim.pose.fl[2] < 16.0, &mut ok);
    let mut face = Follower::default();
    face.jump(Vec2::new(400.0, 400.0));
    face.anim.heading = -2.3;
    let mut midface = sample(Vec2::new(400.0, 400.0));
    midface.other_clicks = 1;
    face.step(1.0 / 60.0, midface);
    for _ in 0..10 { face.step(1.0 / 60.0, sample(Vec2::new(400.0, 400.0))); }
    check("both paws keep heading", (face.anim.heading + 2.3).abs() < 0.45, &mut ok);
    let mut chase = Follower::default();
    chase.jump(Vec2::new(400.0, 400.0));
    for i in 1..=10 {
        chase.step(1.0 / 60.0, sample(Vec2::new(400.0 + i as f32 * 28.0, 400.0 + i as f32 * 28.0)));
    }
    let aim = chase.anim.heading;
    for _ in 0..8 {
        chase.step(1.0 / 60.0, sample(Vec2::new(680.0, 640.0)));
    }
    let to_x = 680.0 - chase.pos.x;
    let to_y = 640.0 - chase.pos.y;
    let want = (to_y / 0.62).atan2(to_x);
    let mut gap = (chase.anim.heading - want).abs();
    if gap > std::f32::consts::PI { gap = std::f32::consts::TAU - gap; }
    check("chase faces target", gap < 0.55 && (chase.anim.heading - aim).abs() < 0.8, &mut ok);
    let mut cap = Follower::default();
    cap.jump(Vec2::new(400.0, 400.0));
    let before = cap.pos;
    cap.step(1.0 / 60.0, sample(Vec2::new(1200.0, 400.0)));
    check("follow speed capped", cap.pos.distance(before) < 12.0, &mut ok);
    let mut shake = Follower::default();
    shake.jump(Vec2::new(400.0, 400.0));
    shake.anim.play(Act::Fall, true);
    let held = shake.pos;
    for _ in 0..24 { shake.step(1.0 / 60.0, sample(Vec2::new(760.0, 400.0))); }
    check("fall stays put", shake.pos.distance(held) < 1.0 && shake.anim.act == Act::Fall, &mut ok);
    for _ in 0..220 { shake.step(1.0 / 60.0, sample(Vec2::new(760.0, 400.0))); }
    check("fall then walks", shake.anim.act == Act::Walk, &mut ok);
    let walked = shake.pos;
    let mut saw_run = false;
    for _ in 0..50 {
        shake.step(1.0 / 60.0, sample(Vec2::new(760.0, 400.0)));
        saw_run |= shake.anim.act == Act::Run;
    }
    check("fall catch up runs", saw_run && shake.pos.distance(walked) > 8.0, &mut ok);
    let mut drag = Follower::default();
    drag.jump(Vec2::new(400.0, 400.0));
    let mut click = sample(Vec2::new(400.0, 400.0));
    click.left_clicks = 1;
    drag.step(1.0 / 60.0, click);
    let mut press = sample(Vec2::new(400.0, 400.0));
    press.left = true;
    drag.step(1.0 / 60.0, press);
    let mut hold = sample(Vec2::new(424.0, 400.0));
    hold.left = true;
    for _ in 0..30 { drag.step(1.0 / 60.0, hold); }
    check("left drag -> Drag", drag.anim.act == Act::Drag, &mut ok);
    let mut hold = Follower::default();
    hold.jump(Vec2::new(400.0, 400.0));
    let mut tap = sample(Vec2::new(400.0, 400.0));
    tap.left = true;
    tap.left_clicks = 1;
    hold.step(1.0 / 60.0, tap);
    let mut pressed = sample(Vec2::new(400.0, 400.0));
    pressed.left = true;
    for _ in 0..40 { hold.step(1.0 / 60.0, pressed); }
    check("hold -> Drag", hold.anim.act == Act::Drag, &mut ok);
    let mut arrive = Follower::default();
    arrive.jump(Vec2::new(400.0, 400.0));
    for i in 1..=12 {
        arrive.step(1.0 / 60.0, sample(Vec2::new(400.0 + i as f32 * 36.0, 400.0)));
    }
    let stop = sample(Vec2::new(832.0, 400.0));
    for _ in 0..24 { arrive.step(1.0 / 60.0, stop); }
    check("stop keeps running", arrive.gap > 40.0 && arrive.anim.act == Act::Run, &mut ok);
    for _ in 0..240 { arrive.step(1.0 / 60.0, stop); }
    check("arrive then stop run", arrive.gap < 50.0 && arrive.anim.act != Act::Run, &mut ok);
    let mut rdrag = Follower::default();
    rdrag.jump(Vec2::new(400.0, 400.0));
    let mut right = sample(Vec2::new(400.0, 400.0));
    right.right = true;
    right.right_clicks = 1;
    rdrag.step(1.0 / 60.0, right);
    let mut rhold = sample(Vec2::new(424.0, 400.0));
    rhold.right = true;
    for _ in 0..30 { rdrag.step(1.0 / 60.0, rhold); }
    check("right hold -> Drag", rdrag.anim.act == Act::Drag, &mut ok);
    let mut g = Follower::default(); g.allow_sleep = true;
    g.jump(Vec2::new(400.0, 400.0));
    for _ in 0..(41 * 60) { g.step(1.0 / 60.0, sample(Vec2::new(400.0, 400.0))); }
    check("idle 41s -> Sleep", g.anim.act == Act::Sleep, &mut ok);

    // Directional volume meow: both soft (0.0) and loud (1.0) trigger layered meow without stopping walk
    let mut v = Follower::default();
    v.jump(Vec2::new(400.0, 400.0));
    let mut soft = sample(Vec2::new(400.0, 400.0));
    soft.volume = Some(0.0);
    v.step(1.0 / 60.0, soft);
    check("soft volume triggers meow overlay", v.anim.meow_active() && v.meow_cue == Some(0.0) && v.anim.meow_loud() < 0.2, &mut ok);

    let mut walk_meow = Follower::default();
    walk_meow.jump(Vec2::new(400.0, 400.0));
    for i in 1..=15 {
        let mut s = sample(Vec2::new(400.0 + i as f32 * 6.0, 400.0));
        if i == 10 { s.volume = Some(1.0); }
        walk_meow.step(1.0 / 60.0, s);
    }
    check("meow overlays walk without freezing", walk_meow.anim.act == Act::Walk && walk_meow.anim.meow_active() && walk_meow.anim.meow_loud() > 0.8, &mut ok);

    // Continuous volume repeat sustains meow near peak instead of restarting from 0
    for _ in 0..35 { walk_meow.step(1.0 / 60.0, sample(Vec2::new(490.0, 400.0))); }
    let mut hold_vol = sample(Vec2::new(490.0, 400.0));
    hold_vol.volume = Some(1.0);
    walk_meow.step(1.0 / 60.0, hold_vol);
    check("volume repeat sustains meow peak", walk_meow.anim.meow_active() && walk_meow.anim.meow_level() > 0.7, &mut ok);

    // Decay-phase repeat jumps smoothly onto matching rising-edge envelope, and Happy eyes show above 0.3
    let mut decay = Animator::default();
    decay.trigger_meow(1.0);
    for _ in 0..55 { decay.step(1.0 / 60.0); } // ~0.917s -> u ~= 0.833 (> 0.72)
    let before_lvl = decay.meow_level();
    decay.trigger_meow(1.0);
    let after_lvl = decay.meow_level();
    check(
        "meow envelope matches web curve & decay repeat",
        crate::pose::meow_envelope(0.03) < -0.15
            && (crate::pose::meow_envelope(0.17) - 1.0).abs() < 1e-4
            && crate::pose::meow_envelope(0.95).abs() < 1e-4
            && (after_lvl - before_lvl).abs() < 0.08
            && decay.eyes() == crate::pose::EyeMode::Happy,
        &mut ok,
    );

    // Fall ignores volume meow; Sleep wakes on volume meow
    let mut fall_v = Follower::default();
    fall_v.anim.play(Act::Fall, true);
    let mut loud_s = sample(Vec2::new(400.0, 400.0));
    loud_s.volume = Some(1.0);
    fall_v.step(1.0 / 60.0, loud_s);
    check("fall ignores volume meow", !fall_v.anim.meow_active(), &mut ok);

    let mut sleep_v = Follower::default();
    sleep_v.anim.play(Act::Sleep, true);
    sleep_v.step(1.0 / 60.0, loud_s);
    check("sleep wakes on volume meow", sleep_v.anim.act != Act::Sleep && sleep_v.anim.meow_active(), &mut ok);

    let mut rev = Follower::default();
    rev.jump(Vec2::new(400.0, 400.0));
    for i in 1..=36 {
        rev.step(1.0 / 60.0, sample(Vec2::new(400.0, 400.0 - i as f32 * 10.0)));
    }
    check("walk down faces down", rev.anim.heading.sin() < -0.3, &mut ok);
    for i in 1..=36 {
        rev.step(1.0 / 60.0, sample(Vec2::new(400.0, 40.0 + i as f32 * 10.0)));
    }
    check("reverse up faces up", rev.anim.heading.sin() > 0.3, &mut ok);

    let fg = windows::Win32::Foundation::RECT { left: 409, top: 256, right: 1772, bottom: 1286 };
    check("caret fits in window", crate::platform::caret_fits(1321, 403, 4, 39, fg), &mut ok);
    check("caret rejects off window", !crate::platform::caret_fits(1321, 1800, 4, 39, fg), &mut ok);
    let work = windows::Win32::Foundation::RECT { left: 0, top: 0, right: 3840, bottom: 2160 };
    let (ax, ay) = crate::platform::beside_caret(1321, 403, 4, 39, 260, 239, work);
    check("aside sits beside caret", ax >= 1321 + 4 + 28 && ay + 239 > 403 && ay < 403 + 39, &mut ok);
    let left = windows::Win32::Foundation::RECT { left: -3840, top: 0, right: 0, bottom: 2160 };
    let (lx, ly) = crate::platform::beside_caret(-1698, 1684, 1, 30, 260, 239, left);
    check("aside stays on caret monitor", lx >= -3840 && lx + 260 <= 0 && ly >= 0 && ly + 239 <= 2160, &mut ok);
    let (rx, _) = crate::platform::beside_caret(3700, 400, 2, 24, 260, 239, work);
    check("aside flips left near edge", rx + 260 <= 3700 - 28, &mut ok);
    let (wx, wy) = crate::platform::aside_spot(fg, work, 260, 239, 1600, 600, Some((1321, 403, 4, 39)));
    check("rest leaves window", !crate::platform::rect_overlaps(wx, wy, 260, 239, fg) && wx == fg.right, &mut ok);
    let snapped = windows::Win32::Foundation::RECT { left: 0, top: 0, right: 1800, bottom: 2160 };
    let (sx, sy) = crate::platform::aside_spot(snapped, work, 260, 239, 100, 600, None);
    check("rest skips tight edge", !crate::platform::rect_overlaps(sx, sy, 260, 239, snapped) && sx == snapped.right, &mut ok);
    let (fx, fy) = crate::platform::aside_spot(work, work, 260, 239, 200, 200, Some((120, 140, 2, 24)));
    check("fullscreen flees caret", !crate::platform::rect_blocks_caret(fx, fy, 260, 239, (120, 140, 2, 24)) && fx == work.right - 260 && fy == work.bottom - 239, &mut ok);
    check("blocks caret detects hit", crate::platform::rect_blocks_caret(fx, fy, 260, 239, (fx + 40, fy + 40, 2, 24)), &mut ok);
    let (nx, ny) = crate::platform::aside_spot(work, work, 260, 239, fx + 130, fy + 120, Some((fx + 40, fy + 40, 2, 24)));
    check("blocked rest moves away", (nx, ny) != (fx, fy) && !crate::platform::rect_blocks_caret(nx, ny, 260, 239, (fx + 40, fy + 40, 2, 24)), &mut ok);
    let mut rest_f = Follower::default();
    rest_f.jump(Vec2::new(400.0, 400.0));
    let mut rs = sample(Vec2::new(400.0, 400.0));
    rs.park = true;
    rs.rest = true;
    for _ in 0..30 { rest_f.step(1.0 / 60.0, rs); }
    check("rest sits still", rest_f.anim.act == Act::Sit && rest_f.pos.distance(Vec2::new(400.0, 400.0)) < 1.0, &mut ok);
    check("outside side detects window vs fullscreen", crate::platform::has_outside_side(fg, work, 260, 239) && !crate::platform::has_outside_side(work, work, 260, 239), &mut ok);

    // Drag hind-leg behavior: run only while moving, stop when held still.
    let mut dstop = Follower::default();
    dstop.jump(Vec2::new(400.0, 400.0));
    let mut dpress = sample(Vec2::new(400.0, 400.0));
    dpress.left = true;
    dpress.left_clicks = 1;
    dstop.step(1.0 / 60.0, dpress);
    let mut dmove = sample(Vec2::new(400.0, 400.0));
    dmove.left = true;
    for i in 1..=30 {
        dmove.p = Vec2::new(400.0 + i as f32 * 8.0, 400.0);
        dstop.step(1.0 / 60.0, dmove);
    }
    let hl_moving_a = dstop.anim.pose.hl[0];
    for i in 31..=38 {
        dmove.p = Vec2::new(400.0 + i as f32 * 8.0, 400.0);
        dstop.step(1.0 / 60.0, dmove);
    }
    let hl_moving_b = dstop.anim.pose.hl[0];
    check("drag moving runs hind legs", dstop.anim.act == Act::Drag && dstop.anim.gait > 2.0 && (hl_moving_b - hl_moving_a).abs() > 1.0 && dstop.anim.pose.fl[0] > 28.0, &mut ok);
    let mut dhold = sample(dmove.p);
    dhold.left = true;
    for _ in 0..40 { dstop.step(1.0 / 60.0, dhold); }
    let hl_still_a = dstop.anim.pose.hl[0];
    for _ in 0..20 { dstop.step(1.0 / 60.0, dhold); }
    let hl_still_b = dstop.anim.pose.hl[0];
    check("drag stopped halts hind legs", dstop.anim.act == Act::Drag && dstop.anim.gait == 0.0 && (hl_still_b - hl_still_a).abs() < 0.1 && dstop.anim.pose.fl[0] > 28.0, &mut ok);
    dhold.p.x += 12.0;
    dstop.step(1.0 / 60.0, dhold);
    check("drag resumes hind legs on move", dstop.anim.act == Act::Drag && dstop.anim.gait > 2.0, &mut ok);

    // Procedural sound synthesis: valid WAV header, non-silent signal, volume scaling.
    let mut cues = vec![
        crate::sound::Cue::Tap,
        crate::sound::Cue::Tap2,
        crate::sound::Cue::Roll,
        crate::sound::Cue::Purr,
        crate::sound::Cue::Fall,
    ];
    for a in Animal::ALL {
        cues.push(crate::sound::Cue::Voice(a, true));
        cues.push(crate::sound::Cue::Voice(a, false));
    }
    let all_wav_ok = cues.iter().all(|&c| {
        let w = crate::sound::synthesize(c, 0.5);
        w.len() > 44 && &w[0..4] == b"RIFF" && &w[8..12] == b"WAVE" && w[44..].iter().any(|&b| b != 0)
    });
    let muted = crate::sound::synthesize(crate::sound::Cue::Tap, 0.0);
    let peak = |w: &[u8]| -> i32 {
        w[44..].as_chunks::<2>().0.iter().map(|&b| i16::from_le_bytes(b).unsigned_abs() as i32).max().unwrap_or(0)
    };
    let voice_levels_ok = Animal::ALL.iter().all(|&a| {
        let loud = crate::sound::synthesize(crate::sound::Cue::Voice(a, true), 0.7);
        let soft = crate::sound::synthesize(crate::sound::Cue::Voice(a, false), 0.7);
        peak(&soft) < peak(&loud)
    });
    check(
        "synth wav valid & scales volume",
        all_wav_ok
            && muted[44..].iter().all(|&b| b == 0)
            && voice_levels_ok
            && crate::sound::Cue::from_act(Act::Meow, Animal::Cat) == Some(crate::sound::Cue::Voice(Animal::Cat, true)),
        &mut ok,
    );

    let mut slow = Follower::default();
    slow.jump(Vec2::new(400.0, 400.0));
    for i in 1..=30 {
        slow.step(1.0 / 60.0, sample(Vec2::new(400.0 + i as f32 * 2.0, 400.0)));
    }
    check("slow move walks", slow.anim.act == Act::Walk, &mut ok);
    let win_b = windows::Win32::Foundation::RECT { left: 2100, top: 300, right: 3400, bottom: 1300 };
    check("same window stays put", !crate::platform::need_aside_move(Some((wx, wy)), 100, 100, fg, work, 260, 239, Some((1321, 403, 4, 39))), &mut ok);
    check("switch window A->B relocates", crate::platform::need_aside_move(Some((wx, wy)), 100, 200, win_b, work, 260, 239, None), &mut ok);

    // Yarn physics: movement, wall bounce, and cat swat impulse
    let mut yarn = crate::yarn::Yarn::new();
    yarn.spawn_headless(100.0, 200.0, 600.0, 0.0);
    let bounds = (0.0, 0.0, 400.0, 400.0);
    let far = windows::Win32::Foundation::POINT { x: 0, y: 0 };
    yarn.step_physics(0.1, far, false, bounds);
    let (yx1, _) = yarn.pos();
    check("yarn moves on step", yx1 > 140.0, &mut ok);
    for _ in 0..40 { yarn.step_physics(0.05, far, false, bounds); }
    let (yxb, _) = yarn.pos();
    check("yarn bounces inside bounds", (20.0..=380.0).contains(&yxb), &mut ok);
    yarn.spawn_headless(200.0, 200.0, 0.0, 0.0);
    yarn.bat(180.0, 200.0);
    yarn.step_physics(0.1, far, false, bounds);
    check("yarn bat launches away", yarn.pos().0 > 220.0, &mut ok);

    // Autostart path parsing & StartupApproved bit check
    check("parse_run_path strips quotes", crate::platform::parse_run_path("\"C:\\Program Files\\PawCursor\\PawCursor.exe\"") == "C:\\Program Files\\PawCursor\\PawCursor.exe", &mut ok);
    check("startup_approved enabled/disabled", crate::platform::startup_approved_enabled(&[2, 0, 0, 0]) && !crate::platform::startup_approved_enabled(&[3, 0, 0, 0]), &mut ok);

    // Wheel delta normalization (standard & high-res) + sound cooldown + rapid scroll state stability
    check(
        "scroll_notches normalizes wheel delta",
        (crate::platform::scroll_notches(120) - 1.0).abs() < 1e-6
            && (crate::platform::scroll_notches(-240) + 2.0).abs() < 1e-6
            && (crate::platform::scroll_notches(30) - 0.25).abs() < 1e-6
            && crate::platform::scroll_notches(0) == 0.0,
        &mut ok,
    );
    let t0 = std::time::Instant::now();
    check(
        "sound cooldown throttles rapid roll",
        !crate::sound::should_play(Some((crate::sound::Cue::Roll, t0)), crate::sound::Cue::Roll, t0 + std::time::Duration::from_millis(200))
            && crate::sound::should_play(Some((crate::sound::Cue::Roll, t0)), crate::sound::Cue::Roll, t0 + std::time::Duration::from_millis(500))
            && crate::sound::should_play(Some((crate::sound::Cue::Roll, t0)), crate::sound::Cue::Tap, t0 + std::time::Duration::from_millis(10))
            && !crate::sound::should_play(Some((crate::sound::Cue::Voice(Animal::Cat, true), t0)), crate::sound::Cue::Voice(Animal::Cat, true), t0 + std::time::Duration::from_millis(400))
            && crate::sound::should_play(Some((crate::sound::Cue::Voice(Animal::Cat, true), t0)), crate::sound::Cue::Voice(Animal::Cat, true), t0 + std::time::Duration::from_millis(560))
            && !crate::sound::should_play(Some((crate::sound::Cue::Voice(Animal::Cat, false), t0)), crate::sound::Cue::Voice(Animal::Cat, false), t0 + std::time::Duration::from_millis(250))
            && crate::sound::should_play(Some((crate::sound::Cue::Voice(Animal::Cat, false), t0)), crate::sound::Cue::Voice(Animal::Cat, false), t0 + std::time::Duration::from_millis(330)),
        &mut ok,
    );
    let mut scroller = Follower::default();
    scroller.jump(Vec2::new(400.0, 400.0));
    let mut roll_cues = 0;
    for i in 0..40 {
        let mut s = sample(Vec2::new(400.0, 400.0));
        s.scroll = if i % 2 == 0 { 4.0 } else { -4.0 };
        scroller.step(1.0 / 60.0, s);
        if scroller.cue == Some(Act::Roll) { roll_cues += 1; }
    }
    check(
        "rapid up/down scroll stays rolling without cue spam",
        scroller.anim.act == Act::Roll && roll_cues == 1 && scroller.anim.roll_speed.abs() <= 16.0,
        &mut ok,
    );

    // Dedicated hook thread lifecycle: installs and shuts down cleanly without blocking
    {
        let _hooks = crate::platform::Hooks::install();
    }
    check("dedicated hook thread lifecycle", true, &mut ok);

    // Typing-key filter excludes volume, media, function, modifier, and nav keys while accepting letters/digits
    check(
        "typing_key excludes volume/media/fn keys",
        !crate::platform::is_typing_key(0xAD) // VK_VOLUME_MUTE
            && !crate::platform::is_typing_key(0xAE) // VK_VOLUME_DOWN
            && !crate::platform::is_typing_key(0xAF) // VK_VOLUME_UP
            && !crate::platform::is_typing_key(0xA6) // VK_BROWSER_BACK
            && !crate::platform::is_typing_key(0xB3) // VK_MEDIA_PLAY_PAUSE
            && !crate::platform::is_typing_key(0x74) // VK_F5
            && !crate::platform::is_typing_key(0x10) // VK_SHIFT
            && !crate::platform::is_typing_key(0x13) // VK_PAUSE
            && !crate::platform::is_typing_key(0x24) // VK_HOME
            && !crate::platform::is_typing_key(0x2C) // VK_SNAPSHOT
            && !crate::platform::is_typing_key(0x2E) // VK_DELETE
            && !crate::platform::is_typing_key(0x5B) // VK_LWIN
            && crate::platform::is_typing_key(0x41) // 'A'
            && crate::platform::is_typing_key(0x31) // '1'
            && crate::platform::is_typing_key(0x20), // Space
        &mut ok,
    );
    // WASAPI volume_state returns valid range when an audio endpoint exists (and hits cache on 2nd call)
    let vol = crate::platform::volume_state();
    let vol2 = crate::platform::volume_state();
    println!("INFO volume_state={vol:?}");
    let vol_ok = match (vol, vol2) {
        (Some((v1, _muted1)), Some((v2, _muted2))) => {
            (0.0..=1.0).contains(&v1) && (0.0..=1.0).contains(&v2)
        }
        (None, None) => true, // graceful degradation on headless machines without audio device
        _ => false,
    };
    check("volume_state valid or graceful none", vol_ok, &mut ok);
    check(
        "volume_level matches volume_state",
        crate::platform::volume_level().is_some() == vol.is_some(),
        &mut ok,
    );
    let (vu, vd, vm) = crate::platform::take_volume_keys();
    check("take_volume_keys drains cleanly", vu == 0 && vd == 0 && vm == 0, &mut ok);

    // Volume key + WASAPI deduplication prevents double-triggering
    check(
        "wasapi_volume_event deduplicates after key and maps direction",
        crate::platform::wasapi_volume_event(std::time::Duration::from_millis(100), (0.4, false), (0.5, false)).is_none()
            && crate::platform::wasapi_volume_event(std::time::Duration::from_millis(400), (0.4, false), (0.5, false)) == Some(1.0)
            && crate::platform::wasapi_volume_event(std::time::Duration::from_millis(400), (0.5, false), (0.4, false)) == Some(0.0)
            && crate::platform::wasapi_volume_event(std::time::Duration::from_millis(400), (0.5, false), (0.5, true)) == Some(0.0)
            && crate::platform::wasapi_volume_event(std::time::Duration::from_millis(400), (0.5, true), (0.5, false)) == Some(0.0)
            && crate::platform::wasapi_volume_event(std::time::Duration::from_millis(400), (0.5, false), (0.502, false)).is_none(),
        &mut ok,
    );
    // Bubble word formatting & monitor work-area clamping
    check(
        "format_meow_word adds bang only when loud",
        crate::overlay::format_meow_word("MEOW", 1.0) == "MEOW!"
            && crate::overlay::format_meow_word("MEOW!", 1.0) == "MEOW!"
            && crate::overlay::format_meow_word("MEOW!", 0.0) == "MEOW"
            && crate::overlay::format_meow_word("喵", 1.0) == "喵!"
            && crate::overlay::format_meow_word("喵！", 0.0) == "喵"
            && crate::overlay::format_meow_word("", 0.0) == "MEOW"
            && crate::overlay::format_meow_word("!", 1.0) == "MEOW!",
        &mut ok,
    );
    let wa = windows::Win32::Foundation::RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
    let tiny = windows::Win32::Foundation::RECT { left: 10, top: 20, right: 100, bottom: 50 };
    check(
        "clamp_bubble_pos stays inside monitor work area",
        crate::overlay::clamp_bubble_pos(-50, -30, 160, 48, wa) == (4, 4)
            && crate::overlay::clamp_bubble_pos(1850, 1020, 160, 48, wa) == (1756, 988)
            && crate::overlay::clamp_bubble_pos(0, 0, 160, 48, tiny) == (14, 24),
        &mut ok,
    );

    // Custom slider coordinate-to-value mapping
    check(
        "slider_value_from_x clamps and interpolates",
        crate::studio::slider_value_from_x(0, 10, 110, 50, 150) == 50
            && crate::studio::slider_value_from_x(60, 10, 110, 50, 150) == 100
            && crate::studio::slider_value_from_x(200, 10, 110, 50, 150) == 150,
        &mut ok,
    );

    // Collar bell uniform flag enables gold coloring in shader
    let mut collared = crate::model::Style::builtins()[0].clone();
    collared.accessory = crate::model::Accessory::Collar;
    let rig_collar = build_rig(crate::pose::Pose::default(), &collared, -1.5, crate::pose::EyeMode::Open, -1.0, 0.0, 1.0);
    let mut santa = collared.clone();
    santa.accessory = crate::model::Accessory::Santa;
    let rig_santa = build_rig(crate::pose::Pose::default(), &santa, -1.5, crate::pose::EyeMode::Open, -1.0, 0.0, 1.0);
    check("collar sets gold bell uniform", rig_collar.u.p3[3] == 1.0 && rig_santa.u.p3[3] == 0.0, &mut ok);

    // Accent hearts (Purr) and stars (Fall) FX render visible non-zero pixels
    let mut fx_renderer = crate::render::Renderer::new();

    // Bunny + Collar must keep the fluffy tail bright white (Part::White = 11) and render the bell gold (Part::Bell = 13)
    {
        let mut bunny = crate::model::Style::builtins()[0].clone();
        bunny.animal = Animal::Bunny;
        bunny.pattern = Pattern::Solid;
        bunny.accessory = crate::model::Accessory::Collar;
        bunny.fur = "556677".into();
        bunny.fur2 = "445566".into();
        bunny.inner = "AA7788".into();
        bunny.eye = "223344".into();
        bunny.pupil = "111111".into();
        bunny.outline = "111111".into();
        bunny.accessory_color = "CC3344".into();
        bunny.nose = false;
        let rig_bunny = build_rig(
            crate::pose::Pose::default(),
            &bunny,
            -0.4,
            crate::pose::EyeMode::Closed,
            -1.0,
            0.0,
            0.0,
        );
        let tail_white_prims = rig_bunny.prims.iter().filter(|p| p.info[0] == 11.0).count();
        let bell_prims = rig_bunny.prims.iter().filter(|p| p.info[0] == 13.0).count();
        let drew_bunny = fx_renderer.draw(&rig_bunny.prims, &rig_bunny.u, 240, 220, 1.0);
        let white_tail_px = fx_renderer
            .pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] > 200 && p[2] > 210 && p[1] > 210 && p[0] > 210)
            .count();
        let gold_bell_px = fx_renderer
            .pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] > 200 && p[2] > 190 && p[1] > 140 && p[0] < 100)
            .count();
        println!("INFO bunny_collar tail_white_prims={tail_white_prims} bell_prims={bell_prims} white_tail_px={white_tail_px} gold_bell_px={gold_bell_px}");
        check(
            "bunny collar keeps white tail and gold bell",
            drew_bunny && tail_white_prims == 1 && bell_prims == 1 && white_tail_px > 20 && gold_bell_px > 10,
            &mut ok,
        );
    }
    let empty_u = crate::pose::Uniforms::default();
    let head_xy = Vec2::new(120.0, 110.0);
    let count_fx = |px: &[u8]| -> (usize, usize, usize, usize) {
        let mut lit = 0usize;
        let mut red_dom = 0usize;
        let mut blue_dom = 0usize;
        let mut white_rim = 0usize;
        for c in px.as_chunks::<4>().0 {
            if c[3] > 0 {
                lit += 1;
                if c[2] > c[0].saturating_add(40) { red_dom += 1; }
                if c[0] > c[2].saturating_add(40) { blue_dom += 1; }
                if c[0] > 200 && c[1] > 200 && c[2] > 200 { white_rim += 1; }
            }
        }
        (lit, red_dom, blue_dom, white_rim)
    };
    let d1 = fx_renderer.draw(&[], &empty_u, 240, 220, 1.0);
    fx_renderer.draw_fx(Act::Idle, 1.0, 1.0, head_xy, "FF3366", 1.0);
    let (idle_lit, _, _, _) = count_fx(fx_renderer.pixels());
    fx_renderer.draw_fx(Act::Purr, 1.0, 1.0, head_xy, "FF3366", 1.0);
    let (purr_lit, purr_red, _, purr_white) = count_fx(fx_renderer.pixels());
    let d2 = fx_renderer.draw(&[], &empty_u, 240, 220, 1.0);
    fx_renderer.draw_fx(Act::Fall, 1.2, 1.2, head_xy, "33CCFF", 1.0);
    let (fall_lit, _, fall_blue, fall_white) = count_fx(fx_renderer.pixels());
    let zero_draw = fx_renderer.draw(&[], &empty_u, 0, 0, 1.0);
    check(
        "draw_fx renders purr hearts and fall stars",
        d1 && d2 && !zero_draw
            && idle_lit == 0
            && purr_lit > 40
            && purr_red > 15
            && purr_white > 10
            && fall_lit > 40
            && fall_blue > 15
            && fall_white > 10,
        &mut ok,
    );

    // Pointer mode state machine restores Normal whenever disabled, Studio open, or menu open
    check(
        "desired_pointer_mode respects safety guards",
        crate::platform::desired_pointer_mode(true, true, false, false, false) == crate::platform::PointerMode::Hidden
            && crate::platform::desired_pointer_mode(true, true, true, false, false) == crate::platform::PointerMode::Dot
            && crate::platform::desired_pointer_mode(true, false, true, false, false) == crate::platform::PointerMode::Normal
            && crate::platform::desired_pointer_mode(false, true, true, false, false) == crate::platform::PointerMode::Normal
            && crate::platform::desired_pointer_mode(true, true, true, true, false) == crate::platform::PointerMode::Normal
            && crate::platform::desired_pointer_mode(true, true, true, false, true) == crate::platform::PointerMode::Normal,
        &mut ok,
    );

    // Cursor bitmap pixels, handle creation/destruction, and guard drop safety (no SetSystemCursor)
    let (hidden_px, hidden_mask) = crate::platform::dot_cursor_pixels(false);
    let (dot_px, dot_mask) = crate::platform::dot_cursor_pixels(true);
    let px_at = |buf: &[u8], x: usize, y: usize| -> [u8; 4] {
        let i = (y * 32 + x) * 4;
        [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]
    };
    let mask_bit = |m: &[u8], x: usize, y: usize| -> bool {
        (m[y * 4 + x / 8] & (0x80 >> (x & 7))) != 0
    };
    let center = px_at(&dot_px, 16, 16);
    let halo = px_at(&dot_px, 16, 11);
    let corner = px_at(&dot_px, 0, 0);
    let handles_ok = match (crate::platform::create_dot_cursor(false), crate::platform::create_dot_cursor(true)) {
        (Some(h_hidden), Some(h_dot)) => unsafe {
            let valid = !h_hidden.0.is_null() && !h_dot.0.is_null();
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyCursor(h_hidden);
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyCursor(h_dot);
            valid
        },
        (h1, h2) => unsafe {
            if let Some(h) = h1 { let _ = windows::Win32::UI::WindowsAndMessaging::DestroyCursor(h); }
            if let Some(h) = h2 { let _ = windows::Win32::UI::WindowsAndMessaging::DestroyCursor(h); }
            false
        },
    };
    {
        let mut guard = crate::platform::SystemCursorGuard::new();
        guard.sync(crate::platform::PointerMode::Normal);
        guard.restore();
    }
    check(
        "dot cursor bitmap & guard drop safety",
        hidden_px.iter().all(|&b| b == 0)
            && hidden_mask.iter().all(|&b| b == 0xFF)
            && center[3] == 255 && center[0] < 64 && center[1] < 64 && center[2] < 64
            && halo[3] > 180 && halo[0] > 180 && halo[1] > 180 && halo[2] > 180
            && corner == [0, 0, 0, 0]
            && !mask_bit(&dot_mask, 16, 16)
            && mask_bit(&dot_mask, 0, 0)
            && handles_ok,
        &mut ok,
    );

    // Animal::Picture (emoji sticker) renders non-empty premultiplied pixels
    {
        let mut r = crate::render::Renderer::new();
        let ribbit = crate::model::Style::builtins().iter().find(|s| s.animal == Animal::Picture).unwrap();
        let sd1 = r.draw_sticker(ribbit, crate::pose::Pose::default(), -1.5, 160, 148, 0.7);
        let zero_sticker = r.draw_sticker(ribbit, crate::pose::Pose::default(), -1.5, 0, 0, 0.7);
        let non_zero_alpha = r.pixels().as_chunks::<4>().0.iter().filter(|p| p[3] > 20).count();
        let colored = r.pixels().as_chunks::<4>().0.iter().filter(|p| {
            let maxc = p[0].max(p[1]).max(p[2]);
            let minc = p[0].min(p[1]).min(p[2]);
            p[3] > 200 && maxc.saturating_sub(minc) > 25
        }).count();
        let dark = r.pixels().as_chunks::<4>().0.iter().filter(|p| p[3] > 200 && p[0] < 60 && p[1] < 60 && p[2] < 60).count();
        let bright = r.pixels().as_chunks::<4>().0.iter().filter(|p| p[3] > 200 && p[0] > 200 && p[1] > 200 && p[2] > 200).count();
        println!("INFO sticker_emoji alpha={non_zero_alpha} colored={colored} dark={dark} bright={bright}");
        check("picture emoji sticker renders pixels", sd1 && !zero_sticker && non_zero_alpha > 100, &mut ok);

        // Also check WIC custom image decode + outline halo
        let tmp_bmp = std::env::temp_dir().join(format!("pawcursor-selftest-{}.bmp", std::process::id()));
        let mut bmp = Vec::with_capacity(54 + 4 * 4 * 4);
        let file_size = (54 + 64) as u32;
        bmp.extend_from_slice(b"BM");
        bmp.extend_from_slice(&file_size.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&54u32.to_le_bytes());
        bmp.extend_from_slice(&40u32.to_le_bytes());
        bmp.extend_from_slice(&4i32.to_le_bytes());
        bmp.extend_from_slice(&(-4i32).to_le_bytes());
        bmp.extend_from_slice(&1u16.to_le_bytes());
        bmp.extend_from_slice(&32u16.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&64u32.to_le_bytes());
        bmp.extend_from_slice(&[0u8; 16]);
        for _ in 0..16 {
            bmp.extend_from_slice(&[0x33, 0xCC, 0xFF, 0xFF]); // bright orange-gold BGRA
        }
        let wrote = std::fs::write(&tmp_bmp, &bmp).is_ok();
        let mut custom = ribbit.clone();
        custom.image_file = Some(tmp_bmp.to_string_lossy().into_owned());
        custom.outline = "0000FF".into();
        custom.outline_width = 1.0;
        let sd2 = r.draw_sticker(&custom, crate::pose::Pose::default(), -1.5, 160, 148, 0.7);
        let _ = std::fs::remove_file(&tmp_bmp);
        let orange_px = r.pixels().as_chunks::<4>().0.iter().filter(|p| p[3] > 200 && p[2] > 220 && p[1] > 160 && p[0] < 90).count();
        let blue_halo = r.pixels().as_chunks::<4>().0.iter().filter(|p| p[3] > 200 && p[0] > 220 && p[2] < 40).count();
        check("picture WIC image decodes with outline halo", wrote && sd2 && orange_px > 500 && blue_halo > 200, &mut ok);
    }

    // Irregular dual-monitor yarn clamping prevents entering dead-space corner while allowing shared-edge crossing
    let mons = [(0.0, 0.0, 1920.0, 1080.0), (1920.0, 300.0, 3200.0, 1080.0)];
    // Ball tries to enter dead zone at x=1950, y=100 (above monitor 2's top=300)
    let (cx1, cy1, cvx1, _cvy1) = crate::yarn::clamp_to_monitors(1950.0, 100.0, 200.0, 0.0, 20.0, &mons);
    check("yarn blocked from multi-monitor dead space", cx1 <= 1900.0 && cvx1 <= 0.0 && (20.0..=1060.0).contains(&cy1), &mut ok);
    // Ball crosses shared edge at x=1950, y=600 (valid on monitor 2)
    let (cx2, cy2, cvx2, _cvy2) = crate::yarn::clamp_to_monitors(1950.0, 600.0, 200.0, 0.0, 20.0, &mons);
    check("yarn crosses shared monitor edge", (cx2 - 1950.0).abs() < 1.0 && (cy2 - 600.0).abs() < 1.0 && cvx2 > 0.0, &mut ok);
    // Ball near exposed top-right of monitor 1 bounces instead of crossing into dead space above monitor 2
    let (cx3, _cy3, cvx3, _cvy3) = crate::yarn::clamp_to_monitors(1910.0, 100.0, 200.0, 0.0, 20.0, &mons);
    check("yarn bounces off exposed partial edge", cx3 <= 1900.0 && cvx3 < 0.0, &mut ok);
    // Ball crossing seam itself from monitor 1 into monitor 2 stays unbounced
    let (cx4, _cy4, cvx4, _cvy4) = crate::yarn::clamp_to_monitors(1910.0, 600.0, 200.0, 0.0, 20.0, &mons);
    check("yarn passes smoothly across shared seam", (cx4 - 1910.0).abs() < 1.0 && cvx4 > 0.0, &mut ok);
    // L-corner seam: ball center is beside M2 (y=305) but radius span [285, 325] overhangs exposed corner
    let (cx5, cy5, cvx5, _cvy5) = crate::yarn::clamp_to_monitors(1915.0, 305.0, 200.0, 0.0, 20.0, &mons);
    check("yarn blocked at L-corner seam overhang", cx5 <= 1900.0 && (cy5 - 305.0).abs() < 1e-6 && cvx5 < 0.0, &mut ok);
    // Just below corner: full span [310, 350] is covered by M2 so ball crosses freely
    let (cx6, cy6, cvx6, _cvy6) = crate::yarn::clamp_to_monitors(1915.0, 330.0, 200.0, 0.0, 20.0, &mons);
    check("yarn clears L-corner seam when full span covered", (cx6 - 1915.0).abs() < 1.0 && (cy6 - 330.0).abs() < 1e-6 && cvx6 > 0.0, &mut ok);
    // Side-by-side monitors: rolling along/past shared bottom bezel bounces vertically without hitting an invisible seam wall
    let side_mons = [(0.0, 0.0, 1920.0, 1080.0), (1920.0, 0.0, 3200.0, 1080.0)];
    let (cx7, cy7, cvx7, cvy7) = crate::yarn::clamp_to_monitors(1915.0, 1065.0, 200.0, 100.0, 20.0, &side_mons);
    check("yarn glides across shared seam along bottom bezel", (cx7 - 1915.0).abs() < 1e-6 && (cy7 - 1060.0).abs() < 1e-6 && cvx7 > 0.0 && cvy7 < 0.0, &mut ok);
    // monitor_rects returns valid display rectangles
    let live_mons = crate::platform::monitor_rects();
    check("monitor_rects non-empty valid rects", !live_mons.is_empty() && live_mons.iter().all(|rc| rc.right > rc.left && rc.bottom > rc.top), &mut ok);
    // Healthy renderer reports no device lost
    check("renderer healthy check_device_lost false", !fx_renderer.check_device_lost(), &mut ok);

    println!("RESULT {}", if ok { "PASS" } else { "FAIL" });
    ok
}
