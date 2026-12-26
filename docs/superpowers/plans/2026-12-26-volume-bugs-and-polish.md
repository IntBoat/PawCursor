# Volume Animation, Bug Fixes & Studio Polish Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fix PawCursor's broken volume-triggered animation by adopting the layered loud/soft meow behavior of `cat-cursor-xi.vercel.app`, eliminate Studio slider drag flicker, and fix all audited rendering, cursor, multi-monitor, and performance issues.

**Architecture:** Keep the single-crate native Windows Rust architecture (`windows = "0.61"`, D3D11 + GDI layered windows, zero external runtime assets). Volume detection combines instant `WH_KEYBOARD_LL` volume-key capture with repaired WASAPI endpoint polling; meow playback becomes a non-blocking pose overlay on `Animator` paired with a cached, head-tracking DPI-aware speech bubble and loud/soft procedural audio; Studio sliders move to a dedicated double-buffered Win32 window class (`PawCursorSlider`); remaining fixes wire up gold collar bell, `style.accent` Purr/Fall FX, safe system cursor hiding + click dot, WIC/GDI `Animal::Picture` stickers, multi-monitor yarn clamping, and D3D11 device-lost/idle optimizations.

**Tech Stack:** Rust (Edition 2024), `windows = "0.61"` (Win32, Direct3D 11, WASAPI, WIC), `glam`, `bytemuck`, `serde`/`serde_json`, HLSL `ps_4_0`.

**Spec:** Approved inline design from the 2026-12-26 brainstorming & codebase audit session (reference implementation: `https://cat-cursor-xi.vercel.app/app.js`).

## Global Constraints

- Single Windows binary (`PawCursor.exe`), Rust Edition 2024, zero new third-party crates (only built-in Windows features in `windows = "0.61"`).
- All logic checks live in `src/selftest.rs` and run via `cargo run -- --selftest` (must exit 0 with `RESULT PASS`) and `cargo clippy --all-targets` (zero warnings).
- Low-level input hooks (`WH_MOUSE_LL`, `WH_KEYBOARD_LL`) must remain on the dedicated `paw-hooks` thread and never call blocking/COM/audio APIs.
- System cursor overrides (`hide_pointer` / `show_dot`) must always restore Windows default cursors (`SPI_SETCURSORS`) on disable, Studio open, tray menu open, session end, or drop.
- All 4 UI languages (`en`, `zh-TW`, `zh-CN`, `ja`) and existing JSON config schema (`settings.json`, `styles.json`) remain backward-compatible.

## Review Focus

1. **System audio device hot-swap or headless machine (no audio endpoint):** `platform::volume_state()` must not cache a stale `IAudioEndpointVolume` after default output changes and must degrade to `None` cleanly when no audio device exists. (Pinned in Task 1.)
2. **Volume key press + WASAPI poll double-trigger & typing-mode hijack:** Pressing `VK_VOLUME_UP`/`DOWN`/`MUTE` must trigger one meow (not two when WASAPI polls 250ms later) and must never set `KEYS` / trigger typing-aside mode. (Pinned in Task 1 & Task 3.)
3. **Continuous volume key hold & interaction with `Fall` / `Sleep` / `Walk`:** Holding volume keys must sustain the meow peak smoothly without resetting to `t=0`, walking must not freeze, `Fall` must ignore meow, and `Sleep` must wake up. (Pinned in Task 2.)
4. **System cursor safety on toggle/exit/Studio open:** Enabling `hide_pointer` must never leave the user with a missing OS cursor when PawCursor exits, pauses, opens Studio, or opens the tray menu. (Pinned in Task 6.)
5. **Irregular multi-monitor geometry for yarn ball & speech bubble:** Non-aligned dual monitors have empty dead-space inside `SM_*VIRTUALSCREEN`; yarn must bounce off actual monitor boundaries (while crossing shared edges) and speech bubbles must clamp inside the active monitor's `work_area`. (Pinned in Task 3 & Task 8.)

---

## File Map

- Modify `Cargo.toml` — add `Win32_Graphics_Imaging` feature for native WIC image decoding (`Animal::Picture`).
- Modify `src/platform.rs` — fix WASAPI `MMDeviceEnumerator` CLSID, endpoint ID refresh & mute state, `VK_VOLUME_*` hook capture, `typing_key()` exclusions, `SystemCursorGuard`, `monitor_rects()`.
- Modify `src/pose.rs` — layered `MeowOverlay` on `Animator` (`trigger_meow`, `meow_envelope`, loud/soft amplitude & vibrato), `p3[3]` gold collar bell flag.
- Modify `src/follower.rs` — directional volume meow triggering without `> 0.6` gate, non-blocking overlay behavior, `Fall` ignore & `Sleep` wake, `meow_loud` cue reporting.
- Modify `src/sound.rs` — cache unscaled `Vec<f32>` samples per cue, add loud/soft voice variants (`Cue::Voice(Animal, bool)`).
- Modify `src/overlay.rs` — cached DPI-scaled dynamic speech bubble with fast move-only updates and monitor `work_area` clamping; `WM_QUERYENDSESSION`/`WM_ENDSESSION` cleanup hook.
- Modify `src/render.rs` — `draw_fx` (hearts/stars using `style.accent`), `Animal::Picture` sticker cache & draw (emoji GDI + WIC image + outline halo), D3D11 device-lost detection & automatic recovery.
- Modify `src/cat.hlsl` — early-out fast path for pixels outside silhouette + shadow bounds before 4x supersample.
- Modify `src/studio.rs` — custom double-buffered `PawCursorSlider` window class, deferred/scoped thumbnail refresh + `rebuild_shelf` on drag end, action-pill `InvalidateRect` on clip finish, `Animal::Picture` preview/badge/thumbnail rendering.
- Modify `src/yarn.rs` — multi-monitor `monitor_rects` boundary clamping & edge crossing, DPI-scaled ball sizing.
- Modify `src/main.rs` — wire volume keys + deduplicated WASAPI delta, head-following speech bubble, `SystemCursorGuard`, `Animal::Picture` desktop rendering, `draw_fx`, `Idle`/`Sit` calm throttling.
- Modify `src/selftest.rs` — add unit/behavior checks for every task and all 5 Review Focus items.

---

### Task 1: Fix WASAPI Volume Polling, Volume Key Hook & Typing-Key Filter

**Files:**
- Modify: `src/platform.rs:1-120`, `src/platform.rs:400-430`
- Test: `src/selftest.rs`

**Interfaces:**
- Consumes: existing `Hooks` thread (`paw-hooks`), `ensure_com_init()` in `src/platform.rs`.
- Produces:
  - `pub fn is_typing_key(vk: u32) -> bool` (pure helper testable without pressing keys)
  - `pub fn take_volume_keys() -> (i32, i32, i32)` returning `(up, down, mute)` counts
  - `pub fn volume_state() -> Option<(f32, bool)>` returning `(scalar_0_to_1, muted)` from the current default `eRender`/`eConsole` endpoint (refreshed whenever default device ID changes)
  - `pub fn volume_level() -> Option<f32>` delegating to `volume_state().map(|(v, _)| v)`

- [ ] **Step 1: Write failing tests in `src/selftest.rs`**

Add checks at the end of `selftest::run()`:
```rust
    // Typing-key filter excludes volume, media, and function keys while accepting letters/digits
    check(
        "typing_key excludes volume/media/fn keys",
        !crate::platform::is_typing_key(0xAD) // VK_VOLUME_MUTE
            && !crate::platform::is_typing_key(0xAE) // VK_VOLUME_DOWN
            && !crate::platform::is_typing_key(0xAF) // VK_VOLUME_UP
            && !crate::platform::is_typing_key(0xB3) // VK_MEDIA_PLAY_PAUSE
            && !crate::platform::is_typing_key(0x74) // VK_F5
            && crate::platform::is_typing_key(0x41) // 'A'
            && crate::platform::is_typing_key(0x20), // Space
        &mut ok,
    );
    // WASAPI volume_state returns valid range when an audio endpoint exists
    let vol_ok = match crate::platform::volume_state() {
        Some((v, _muted)) => (0.0..=1.0).contains(&v),
        None => true, // graceful degradation on headless machines without audio device
    };
    check("volume_state valid or graceful none", vol_ok, &mut ok);
    let (vu, vd, vm) = crate::platform::take_volume_keys();
    check("take_volume_keys drains cleanly", vu == 0 && vd == 0 && vm == 0, &mut ok);
```

- [ ] **Step 2: Run selftest to verify it fails to compile**

Run: `cargo run -- --selftest`
Expected: FAIL (`is_typing_key`, `volume_state`, `take_volume_keys` not found).

- [ ] **Step 3: Implement volume key hook, `is_typing_key`, and fixed WASAPI `volume_state` in `src/platform.rs`**

- Import `MMDeviceEnumerator` (the CLSID) alongside `IMMDeviceEnumerator` from `windows::Win32::Media::Audio`, plus `CoTaskMemFree` from `windows::Win32::System::Com`.
- Add atomics `VOL_UP`, `VOL_DOWN`, `VOL_MUTE: AtomicI32` and `pub fn take_volume_keys() -> (i32, i32, i32)`.
- In `key_hook`: on `WM_KEYDOWN` (`0x100`) / `WM_SYSKEYDOWN` (`0x104`), ALWAYS check `k.vkCode` for `0xAF` (`VOL_UP`), `0xAE` (`VOL_DOWN`), `0xAD` (`VOL_MUTE`) regardless of `TRACK_KEYS`; only increment `KEYS` when `TRACK_KEYS` is true and `typing_key(k.vkCode)` is true.
- Extract pure `pub fn is_typing_key(vk: u32) -> bool` excluding modifiers (`0x10..=0x12`, `0x14`, `0x1B`, `0x5B..=0x5D`, `0x90..=0x91`, `0xA0..=0xA5`), media/browser/volume keys (`0xA6..=0xB7`), function keys (`0x70..=0x87`), and navigation/system keys (`0x13`, `0x21..=0x2E`, `0x2C`). Keep `typing_key(vk)` calling `is_typing_key(vk)` plus the `Alt`/`Ctrl`/`Win` modifier check.
- In `volume_state() -> Option<(f32, bool)>`: cache `(IMMDeviceEnumerator, String /* device_id */, IAudioEndpointVolume)` in thread-local storage. Create `IMMDeviceEnumerator` with `CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)` (NOT `&IMMDeviceEnumerator::IID`!). On each call, query `enumerator.GetDefaultAudioEndpoint(eRender, eConsole)` and its `GetId()` (freeing the PWSTR via `CoTaskMemFree`); if the ID matches the cached endpoint, reuse the cached `IAudioEndpointVolume`, otherwise activate the new device's `IAudioEndpointVolume`. Read both `GetMasterVolumeLevelScalar()` and `GetMute()`.

- [ ] **Step 4: Run selftest and clippy to verify pass**

Run: `cargo clippy --all-targets && cargo run -- --selftest`
Expected: zero warnings, `RESULT PASS`.

- [ ] **Step 5: Commit**

```bash
git add src/platform.rs src/selftest.rs
git commit -m "fix(platform): repair WASAPI CLSID, handle device swap, and capture volume keys in hook"
```

---

### Task 2: Web-Style Layered Meow Animation & Loud/Soft Procedural Voice

**Files:**
- Modify: `src/pose.rs:190-265`, `src/pose.rs:305-325`, `src/pose.rs:505-525`
- Modify: `src/follower.rs:1-313`
- Modify: `src/sound.rs:1-291`
- Modify: `src/main.rs:340-355` (signature sync for `sound::play`)
- Test: `src/selftest.rs`

**Interfaces:**
- Consumes: `Act`, `Animator`, `Follower`, `MouseSample`, `sound::play`.
- Produces:
  - `Animator::trigger_meow(&mut self, loud: f32)` (activates/sustains layered meow overlay; `loud` clamped to `0.0..=1.0`)
  - `Animator::meow_active(&self) -> bool`
  - `Animator::meow_loud(&self) -> f32` (current smoothed loudness `0.0..=1.0`)
  - `Animator::meow_level(&self) -> f32` (current envelope `0.0..=1.0` for bubble fade/scale)
  - `pub fn meow_envelope(u: f32) -> f32` (matches `cat-cursor-xi.vercel.app`: `smooth((u - 0.03)/0.14) * (1.0 - smooth((u - 0.72)/0.23)) - 0.16 * bump(u, 0.03, 0.05)`)
  - `Follower.meow_cue: Option<f32>` (emits `Some(loud)` whenever a volume event triggers/re-triggers meow, independent of `Follower.cue`)
  - `sound::Cue::Voice(Animal, bool)` (`bool` = `loud`; `Cue::from_act(Act::Meow, animal)` maps to `Some(Cue::Voice(animal, true))`) and `sound::play_voice(animal: Animal, loud: bool, enabled: bool, volume: f64)`

- [ ] **Step 1: Write failing tests in `src/selftest.rs`**

Replace the obsolete `quiet volume no meow` / `loud volume meow` block (lines 166–173) with:
```rust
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
```
Also update the `sound::synthesize` check in `selftest.rs` to test both `Cue::Voice(a, true)` and `Cue::Voice(a, false)`.

- [ ] **Step 2: Run selftest to verify it fails**

Run: `cargo run -- --selftest`
Expected: FAIL (`meow_active`, `meow_cue`, `Cue::Voice(a, bool)` not found / old behavior fails).

- [ ] **Step 3: Implement layered meow overlay in `src/pose.rs` & `src/follower.rs`, and loud/soft voice + raw PCM cache in `src/sound.rs`**

- In `src/pose.rs`:
  - Add `pub fn meow_envelope(u: f32) -> f32` matching `cat-cursor-xi.vercel.app`: `up = 0.17`, `down = 0.72`, `end = 0.95`, pre-dip `-0.16 * bump(u, 0.03, 0.05)` where `bump(x, c, w) = (1.0 - ((x - c) / w).powi(2)).max(0.0).powi(2)`.
  - Add overlay fields to `Animator`: `meow_active: bool`, `meow_t: f32`, `meow_clock: f32`, `meow_loud: f32`, `meow_to: f32` (duration `1.1s`).
  - Implement `trigger_meow(&mut self, loud: f32)`: if `self.act == Act::Fall` return. If not active, initialize `{ active: true, t: 0.0, clock: 0.0, loud, to: loud }`. If already active, set `meow_to = loud`; if `meow_t > 0.72`, binary-search `0.05..=0.17` (12 steps) to match current envelope on the rising edge; else if `meow_t > 0.17`, clamp `meow_t = 0.17`.
  - In `Animator::step(dt)`: advance `meow_t += dt / 1.1`, `meow_clock += dt`, lerp `meow_loud += (meow_to - meow_loud) * (1.0 - (-dt / 0.05).exp())`; clear when `meow_t >= 1.0 || self.act == Act::Fall`.
  - In `Animator::target()`: apply `apply_meow(&mut p, v, loud, clock)` BOTH for standalone `Act::Meow` (Studio preview, `u = (self.t / 1.1).clamp(0.0, 1.0)`, `loud = 1.0`) AND whenever `self.meow_active && self.act != Act::Meow`:
    - `amp = v * (0.6 + 0.4 * loud)`, `m = clamp01(v)`, `vib = v.max(0.0) * loud`
    - `p.head_pitch += 0.33 * amp`, `p.head[2] += 4.5 * amp`, `p.ear_back += 0.35 * amp`
    - `p.mouth = p.mouth.max(m * (0.62 + 0.38 * loud) * (1.0 + 0.07 * (clock * 41.0).sin()))`
    - `p.head[1] += 0.5 * vib * (clock * 67.0).sin()`
  - In `Animator::eyes()`: return `EyeMode::Happy` when `self.meow_active && self.meow_level() > 0.3` (unless `Act::Fall`).
- In `src/follower.rs`:
  - Add `pub meow_cue: Option<f32>` to `Follower`, reset to `None` at start of `step()`.
  - Remove the `else if let Some(v) = m.volume.filter(|v| *v > 0.6)` branch from the mutually exclusive state-machine chain!
  - Instead, handle `if let Some(loud) = m.volume` right before/alongside the state machine (when `act != Act::Fall` and `shake != Some(Act::Fall)`): reset `self.idle = 0.0`, wake from `Act::Sleep | Act::Wake` to `Act::Idle`, call `self.anim.trigger_meow(loud)`, and set `self.meow_cue = Some(loud)`.
- In `src/sound.rs`:
  - Change `Cue::Voice(Animal)` to `Cue::Voice(Animal, bool)` (`true` = loud, `false` = soft: soft is ~0.68x gain and slightly gentler pitch contour; loud has full energy).
  - Add a `raw_cache` inside the audio worker mapping `Cue -> Arc<Vec<f32>>` so `synthesize_from_samples(&samples, volume)` only runs gain/PCM encoding when volume changes instead of re-synthesizing sine/noise waves.
  - Add `pub fn play_voice(animal: Animal, loud: bool, enabled: bool, volume: f64)` with cooldown `550ms` for loud and `320ms` for soft (matching web `gap: O>.5?.7:.35`).
- Update `src/main.rs` to call `sound::play_voice` on `self.follower.meow_cue`.

- [ ] **Step 4: Run selftest and clippy to verify pass**

Run: `cargo clippy --all-targets && cargo run -- --selftest`
Expected: zero warnings, `RESULT PASS`.

- [ ] **Step 5: Commit**

```bash
git add src/pose.rs src/follower.rs src/sound.rs src/main.rs src/selftest.rs
git commit -m "feat(volume): add web-style layered loud/soft meow overlay and voice synthesis"
```

---

### Task 3: Volume Event Deduplication & Head-Following DPI-Aware Speech Bubble

**Files:**
- Modify: `src/overlay.rs:190-377`
- Modify: `src/main.rs:70-95`, `src/main.rs:210-230`, `src/main.rs:340-360`
- Test: `src/selftest.rs`

**Interfaces:**
- Consumes: `platform::take_volume_keys()`, `platform::volume_state()`, `platform::work_area()`, `Follower::anim.meow_active()/meow_loud()/meow_level()`.
- Produces:
  - `pub fn format_meow_word(base: &str, loud: f32) -> String` (in `src/overlay.rs`)
  - `pub fn clamp_bubble_pos(x: i32, y: i32, w: i32, h: i32, work: RECT) -> (i32, i32)` (in `src/overlay.rs`)
  - `pub fn wasapi_volume_event(since_key: Duration, prev: (f32, bool), cur: (f32, bool)) -> Option<f32>` (in `src/platform.rs`, suppresses duplicate WASAPI events within 350ms of a volume key press)
  - `Overlay::update_bubble(&mut self, text: &str, x: i32, y: i32, scale: f32, alpha: f32)` (caches rendered DIB for `(text, quantized_scale)` and only moves/updates alpha when unchanged)

- [ ] **Step 1: Write failing tests in `src/selftest.rs`**

```rust
    // Volume key + WASAPI deduplication prevents double-triggering
    check(
        "wasapi_volume_event deduplicates after key and maps direction",
        crate::platform::wasapi_volume_event(std::time::Duration::from_millis(100), (0.4, false), (0.5, false)).is_none()
            && crate::platform::wasapi_volume_event(std::time::Duration::from_millis(400), (0.4, false), (0.5, false)) == Some(1.0)
            && crate::platform::wasapi_volume_event(std::time::Duration::from_millis(400), (0.5, false), (0.4, false)) == Some(0.0)
            && crate::platform::wasapi_volume_event(std::time::Duration::from_millis(400), (0.5, false), (0.5, true)) == Some(0.0),
        &mut ok,
    );
    // Bubble word formatting & monitor work-area clamping
    check(
        "format_meow_word adds bang only when loud",
        crate::overlay::format_meow_word("MEOW", 1.0) == "MEOW!"
            && crate::overlay::format_meow_word("MEOW!", 1.0) == "MEOW!"
            && crate::overlay::format_meow_word("MEOW!", 0.0) == "MEOW"
            && crate::overlay::format_meow_word("喵", 1.0) == "喵!",
        &mut ok,
    );
    let wa = windows::Win32::Foundation::RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
    check(
        "clamp_bubble_pos stays inside monitor work area",
        crate::overlay::clamp_bubble_pos(-50, -30, 160, 48, wa) == (4, 4)
            && crate::overlay::clamp_bubble_pos(1850, 1020, 160, 48, wa) == (1756, 988),
        &mut ok,
    );
```

- [ ] **Step 2: Run selftest to verify it fails**

Run: `cargo run -- --selftest`
Expected: FAIL (`format_meow_word`, `clamp_bubble_pos` not found).

- [ ] **Step 3: Implement cached dynamic speech bubble in `src/overlay.rs` and volume dedup + head tracking in `src/main.rs`**

- In `src/overlay.rs`:
  - Add `pub fn format_meow_word(base: &str, loud: f32) -> String`: trim trailing `'!'`/`'！'` from `base`; if `loud > 0.5` append `'!'`, else return trimmed base (fallback `"MEOW"` if empty).
  - Add `pub fn clamp_bubble_pos(x: i32, y: i32, w: i32, h: i32, work: RECT) -> (i32, i32)` clamping to `[work.left + 4 .. work.right - w - 4]` and `[work.top + 4 .. work.bottom - h - 4]`.
  - Add a small `BubbleCache` struct owned by `Overlay` holding `{ dc: HDC, bmp: HBITMAP, old: HGDIOBJ, w: i32, h: i32, key: (String, i32) }` (cleaned up in `Drop`).
  - Implement `Overlay::update_bubble(&mut self, text: &str, cx: i32, top_y: i32, scale: f32, alpha: f32)`:
    - Compute DPI/loudness-scaled pixel size (e.g. width `max(120, text_w + 36) * scale`, height `44 * scale`).
    - Rebuild the rounded-pill DIB only when `(text, scaled_h)` changes.
    - Clamp `(cx - w/2, top_y - h)` against `platform::work_area(cx, top_y)` using `clamp_bubble_pos`.
    - Call `UpdateLayeredWindow` with `SourceConstantAlpha = (alpha.clamp(0.0, 1.0) * 255.0) as u8` and `ShowWindow(SW_SHOWNA)` if hidden.
- In `src/main.rs`:
  - Replace `last_vol_level: Option<f32>` with `last_vol_state: Option<(f32, bool)>` and `last_vol_key_at: Instant`.
  - Each frame, drain `(vu, vd, vm) = platform::take_volume_keys()`:
    - If `vu > 0`: `volume = Some(1.0)`, `last_vol_key_at = Instant::now()`.
    - Else if `vd > 0 || vm > 0`: `volume = Some(0.0)`, `last_vol_key_at = Instant::now()`.
    - Else every `200ms`: poll `platform::volume_state()`. If `last_vol_key_at.elapsed() > Duration::from_millis(350)` and `(prev, cur)` differs (`(nv - pv).abs() > 0.005` or `nm != pm`), emit `Some(1.0)` when `nv > pv + 0.005 && !nm` else `Some(0.0)`. Always update `last_vol_state = cur`.
  - While `self.follower.anim.meow_active()` and `self.follower.anim.meow_level() > 0.05`:
    - Call `self.overlay.update_bubble(&format_meow_word(&word, loud), sx, sy - head_offset, dpi_scale * mix(0.78, 1.0, loud), smooth(level / 0.35))` every frame so the bubble smoothly follows the pet!
  - Keep `Fall` (`word`) and `Sleep` (`"Zzz"`) bubbles using `update_bubble` while `Instant::now() <= self.bubble_until`, hiding when neither meow nor timed bubble is active.

- [ ] **Step 4: Run selftest and clippy to verify pass**

Run: `cargo clippy --all-targets && cargo run -- --selftest`
Expected: zero warnings, `RESULT PASS`.

- [ ] **Step 5: Commit**

```bash
git add src/overlay.rs src/main.rs src/selftest.rs
git commit -m "feat(overlay): add cached head-tracking speech bubble and volume key/WASAPI dedup"
```

---

### Task 4: Fix Studio Slider Drag Flicker & Action Pill Highlight Refresh

**Files:**
- Modify: `src/studio.rs:90-120`, `src/studio.rs:340-360`, `src/studio.rs:885-960`, `src/studio.rs:1565-1610`, `src/studio.rs:1745-1889`
- Test: `src/selftest.rs`

**Interfaces:**
- Consumes: `scratch_paint`, `with_gdi`, `pill_cached`, `px`, `WM_HSCROLL` in `src/studio.rs`.
- Produces:
  - `pub fn slider_value_from_x(x: i32, left: i32, right: i32, lo: i32, hi: i32) -> i32` (pure helper in `src/studio.rs`)
  - Custom Win32 class `"PawCursorSlider"` replacing `"msctls_trackbar32"` with zero-flicker `WM_ERASEBKGND => LRESULT(1)` + `WM_PAINT` double-buffered `scratch_paint`.

- [ ] **Step 1: Write failing test in `src/selftest.rs`**

```rust
    // Custom slider coordinate-to-value mapping
    check(
        "slider_value_from_x clamps and interpolates",
        crate::studio::slider_value_from_x(0, 10, 110, 50, 150) == 50
            && crate::studio::slider_value_from_x(60, 10, 110, 50, 150) == 100
            && crate::studio::slider_value_from_x(200, 10, 110, 50, 150) == 150,
        &mut ok,
    );
```

- [ ] **Step 2: Run selftest to verify it fails**

Run: `cargo run -- --selftest`
Expected: FAIL (`slider_value_from_x` not found).

- [ ] **Step 3: Implement `"PawCursorSlider"`, throttle drag thumb refresh, and fix action-pill highlight in `src/studio.rs`**

- Register window class `"PawCursorSlider"` in `open()` with `slider_proc`.
- Store slider state `(lo, hi, pos, dragging)` per HWND in a small thread-local `SLIDERS: RefCell<Vec<SliderState>>` (cleaned up on `WM_DESTROY` and `studio` destroy).
- `slider_proc` handles:
  - `WM_ERASEBKGND => LRESULT(1)` (eliminates the direct white erase flash!)
  - `WM_PAINT`: `BeginPaint` → `scratch_paint(hdc, rc, ...)` drawing card fill, track pill, accent fill up to thumb, and circular thumb (dimmed when `!IsWindowEnabled(hwnd)`).
  - `WM_LBUTTONDOWN` / `WM_MOUSEMOVE` (when captured) / `WM_LBUTTONUP`: compute value via `slider_value_from_x`, update state, `InvalidateRect(Some(hwnd), None, false)` (erase = `false`!), and notify parent `SendMessageW(parent, WM_HSCROLL, WPARAM(SB_THUMBTRACK or SB_ENDSCROLL), LPARAM(hwnd))`.
  - `WM_KEYDOWN`: `VK_LEFT`/`VK_RIGHT`/`VK_HOME`/`VK_END` support + `SB_ENDSCROLL`.
  - `TBM_SETRANGE` / `TBM_SETPOS` / `TBM_GETPOS` messages supported directly inside `slider_proc` so existing `set_slider()` and `slider_pos()` callers work unchanged!
- In `WM_HSCROLL` (`studio_proc`):
  - Track whether the edited slider belongs to the Style tab (`ID_EYE_SIZE..=ID_OUTLINE_W`) vs Cursor tab (`ID_SIZE`, `ID_OPACITY`, `ID_VOLUME`, `ID_RUN`).
  - Never call `refresh_thumb` for Cursor-tab sliders!
  - For Style-tab sliders: only call `refresh_thumb(hwnd)` at most once every 120ms while dragging, and on `SB_ENDSCROLL` call `rebuild_shelf(hwnd)` + `refresh_thumb(hwnd)` (so cloning a built-in via slider updates the shelf immediately).
- In `studio::tick()`: when `p.anim.finished()` resets `p.anim.play(Act::Idle, false)` and `PLAYING.store(Act::Idle as i32)`, loop `0..Act::ALL.len()` and call `InvalidateRect(Some(dlg(hwnd, ID_ACT0 + i)), None, false)` so the active pill highlight updates immediately.

- [ ] **Step 4: Run selftest and clippy to verify pass**

Run: `cargo clippy --all-targets && cargo run -- --selftest`
Expected: zero warnings, `RESULT PASS`.

- [ ] **Step 5: Commit**

```bash
git add src/studio.rs src/selftest.rs
git commit -m "fix(studio): replace trackbar with flicker-free custom slider and refresh action pills"
```

---

### Task 5: Gold Collar Bell Fix & `style.accent` Hearts/Stars FX

**Files:**
- Modify: `src/pose.rs:1010-1025`
- Modify: `src/render.rs:250-305`
- Modify: `src/main.rs:375-385`
- Test: `src/selftest.rs`

**Interfaces:**
- Consumes: `Accessory::Collar`, `Style.accent`, `hex_to_rgba`, `Act::Purr`, `Act::Fall`, `Renderer.bits`.
- Produces:
  - `RigFrame.u.p3[3] == 1.0` when `s.accessory == Accessory::Collar`, else `0.0`.
  - `Renderer::draw_fx(&mut self, act: Act, t: f32, time: f32, head_xy: Vec2, accent_hex: &str, scale: f32)`

- [ ] **Step 1: Write failing tests in `src/selftest.rs`**

```rust
    // Collar bell uniform flag enables gold coloring in shader
    let mut collared = crate::model::Style::builtins()[0].clone();
    collared.accessory = crate::model::Accessory::Collar;
    let rig_collar = build_rig(Pose::default(), &collared, -1.5, EyeMode::Open, -1.0, 0.0, 1.0);
    let mut santa = collared.clone();
    santa.accessory = crate::model::Accessory::Santa;
    let rig_santa = build_rig(Pose::default(), &santa, -1.5, EyeMode::Open, -1.0, 0.0, 1.0);
    check("collar sets gold bell uniform", rig_collar.u.p3[3] == 1.0 && rig_santa.u.p3[3] == 0.0, &mut ok);
```

- [ ] **Step 2: Run selftest to verify it fails**

Run: `cargo run -- --selftest`
Expected: FAIL (`collar sets gold bell uniform` fails because `p3[3]` is `0.0`).

- [ ] **Step 3: Fix `p3[3]` in `src/pose.rs` and add `draw_fx` in `src/render.rs` + `src/main.rs`**

- In `src/pose.rs:1018`: set `p3: [0.17 * shadow, s.pupil_size, s.animal.index() as f32, if s.accessory == Accessory::Collar { 1.0 } else { 0.0 }]`.
- In `src/render.rs`: add `pub fn draw_fx(&mut self, act: Act, t: f32, time: f32, head_xy: Vec2, accent_hex: &str, scale: f32)`:
  - Parse `accent_hex` via `crate::model::hex_to_rgba`.
  - When `act == Act::Purr`: draw 3 gently rising heart sprites above `head_xy` (white outline + accent fill, smooth fade-in/out over `Act::Purr`'s 2.6s duration).
  - When `act == Act::Fall`: draw 3 orbiting 4-point star sprites in an ellipse above `head_xy` (white outline + accent fill, fading out near the end of 3.6s).
  - Alpha-composite cleanly with premultiplied BGRA onto `self.bits`.
- Call `self.renderer.draw_fx(act, self.follower.anim.t, self.follower.anim.time, Vec2::new(rig.u.head_c[0], rig.u.head_c[1]), &style.accent, z as f32)` in `src/main.rs` right after `draw_taps` (and in `src/studio.rs::tick` so Studio preview also shows hearts/stars when previewing `Purr` / `Fall`!).

- [ ] **Step 4: Run selftest and clippy to verify pass**

Run: `cargo clippy --all-targets && cargo run -- --selftest`
Expected: zero warnings, `RESULT PASS`.

- [ ] **Step 5: Commit**

```bash
git add src/pose.rs src/render.rs src/main.rs src/studio.rs src/selftest.rs
git commit -m "fix(render): enable gold collar bell uniform and draw accent hearts/stars FX"
```

---

### Task 6: Safe System Cursor Hiding (`hide_pointer`) & Click Dot (`show_dot`)

**Files:**
- Modify: `src/platform.rs`
- Modify: `src/overlay.rs` (handle `WM_QUERYENDSESSION`/`WM_ENDSESSION` to restore cursor before Windows shutdown)
- Modify: `src/main.rs:70-165`, `src/main.rs:200-210`, `src/main.rs:380-395`
- Test: `src/selftest.rs`

**Interfaces:**
- Consumes: `model.settings.hide_pointer`, `model.settings.show_dot`, `studio::is_open()`, `MENU_OPEN`.
- Produces:
  - `#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum PointerMode { Normal, Hidden, Dot }` in `src/platform.rs`
  - `pub fn desired_pointer_mode(enabled: bool, hide_pointer: bool, show_dot: bool, studio_open: bool, menu_open: bool) -> PointerMode`
  - `pub struct SystemCursorGuard` with `pub fn new() -> Self`, `pub fn sync(&mut self, mode: PointerMode)`, `pub fn restore(&mut self)` (also called in `Drop`)

- [ ] **Step 1: Write failing tests in `src/selftest.rs`**

```rust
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
```

- [ ] **Step 2: Run selftest to verify it fails**

Run: `cargo run -- --selftest`
Expected: FAIL (`PointerMode`, `desired_pointer_mode` not found).

- [ ] **Step 3: Implement `SystemCursorGuard` in `src/platform.rs`, wire into `src/main.rs` & `src/overlay.rs`**

- In `src/platform.rs`:
  - Define `PointerMode` and `desired_pointer_mode(...)`.
  - Implement `create_dot_cursor(dot: bool) -> Option<HCURSOR>`: build a 32×32 ARGB DIB + 1-bpp mask bitmap using `CreateIconIndirect` (`fIcon: false`, `xHotspot: 16`, `yHotspot: 16`); if `dot` is false leave pixels transparent (`0x00000000`, mask all `0xFF` so cursor is invisible), if `dot` is true draw a crisp 3.5px dark core + 1.5px white halo dot centered at `(16, 16)`.
  - Implement `SystemCursorGuard`: stores `active: PointerMode`; on `sync(mode)`:
    - If `mode == self.active` return immediately (zero per-frame Win32 calls!).
    - If `mode == PointerMode::Normal`: call `SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_SENDCHANGE)` and set `self.active = PointerMode::Normal`.
    - Otherwise: create cursor handle and call `SetSystemCursor(hcursor, OCR_NORMAL)` (note: `SetSystemCursor` takes ownership of `hcursor` on success; destroy it only on failure) and set `self.active = mode`.
  - In `Drop for SystemCursorGuard`: call `self.restore()` unconditionally if `self.active != PointerMode::Normal`.
  - Also provide `pub fn restore_system_cursors()` so `overlay.rs` can invoke it on `WM_ENDSESSION`.
- In `src/main.rs`:
  - Add `cursor_guard: platform::SystemCursorGuard` to `App`.
  - Remove the ineffective `SetCursor(None)` block; call `self.cursor_guard.sync(desired_pointer_mode(...))` both in the disabled early-return path and the normal render path.

- [ ] **Step 4: Run selftest and clippy to verify pass**

Run: `cargo clippy --all-targets && cargo run -- --selftest`
Expected: zero warnings, `RESULT PASS`.

- [ ] **Step 5: Commit**

```bash
git add src/platform.rs src/overlay.rs src/main.rs src/selftest.rs
git commit -m "fix(cursor): implement safe SystemCursorGuard for hide_pointer and show_dot"
```

---

### Task 7: `Animal::Picture` Emoji & Custom Image Sticker Rendering

**Files:**
- Modify: `Cargo.toml` (add `"Win32_Graphics_Imaging"` to `windows` features)
- Modify: `src/platform.rs` (make `pub fn ensure_com_init()` public for WIC decoding)
- Modify: `src/render.rs` (add `draw_sticker(...)` + cached decoded WIC/GDI sticker bitmap with outline halo)
- Modify: `src/main.rs:373-385`
- Modify: `src/studio.rs:800-885`, `src/studio.rs:1880-1889`
- Test: `src/selftest.rs`

**Interfaces:**
- Consumes: `Style { animal, emoji, image_file, outline, outline_width }`, `Pose`, `Animator` heading/spin/squash, `Renderer`.
- Produces:
  - `Renderer::draw_sticker(&mut self, style: &Style, pose: Pose, heading: f32, w: u32, h: u32, scale: f32)` rendering premultiplied BGRA emoji or WIC-decoded image with configurable sticker border and squash/tilt/bounce animation into `Renderer.bits`.
  - `pub fn sticker_has_pixels(bytes: &[u8]) -> bool` (helper or direct `Renderer::pixels()` verification).

- [ ] **Step 1: Write failing test in `src/selftest.rs`**

```rust
    // Animal::Picture (emoji sticker) renders non-empty premultiplied pixels
    {
        let mut r = crate::render::Renderer::new();
        let ribbit = crate::model::Style::builtins().iter().find(|s| s.animal == Animal::Picture).unwrap();
        r.draw_sticker(ribbit, Pose::default(), -1.5, 160, 148, 0.7);
        let non_zero_alpha = r.pixels().chunks_exact(4).filter(|p| p[3] > 20).count();
        check("picture emoji sticker renders pixels", non_zero_alpha > 100, &mut ok);
    }
```

- [ ] **Step 2: Run selftest to verify it fails**

Run: `cargo run -- --selftest`
Expected: FAIL (`draw_sticker` not found).

- [ ] **Step 3: Implement `draw_sticker` with WIC + GDI Emoji + sticker outline in `src/render.rs`, wire into `main.rs` and `studio.rs`**

- Add `"Win32_Graphics_Imaging"` to `Cargo.toml`.
- In `src/render.rs`:
  - Add a small cached `StickerCache { key: String, w: i32, h: i32, bgra: Vec<u8> }` field on `Renderer`.
  - Key = `(image_file, emoji, outline_hex, outline_width_bits)` so decoding & halo dilation run only when the sticker changes, NOT every frame!
  - Decode path:
    - If `style.image_file` is `Some(path)` and exists: decode with WIC (`CLSID_WICImagingFactory`, `CreateDecoderFromFilename`, `WICConvertBitmapSource` to `GUID_WICPixelFormat32bppPBGRA`, `IWICBitmapScaler` to fit within 128×128 preserving aspect ratio).
    - Otherwise (or if WIC decode fails): rasterize `style.emoji` (fallback `"🐾"`) into a 128×128 32-bit DIB using GDI `Segoe UI Emoji` font (converting GDI's zero-alpha color pixels to premultiplied alpha via black/white-background alpha recovery or luminance/chroma difference so color emoji render vividly!).
  - Apply sticker border dilation (`style.outline`, radius proportional to `style.outline_width`) onto the cached 128×128 BGRA sprite once.
  - In `draw_sticker(...)`: clear `self.bits`, draw soft ground shadow ellipse, then blit the cached sticker sprite centered at `(ORIGIN_U.x * scale, h - (ORIGIN_U.y + bounce) * scale)` with bilinear sampling applying `pose.squash`, slight horizontal flip based on `heading.cos()`, and roll (`pose.roll_x` / `pose.roll_y`)!
- In `src/main.rs` and `src/studio.rs` (preview, badge, and shelf thumbnails): branch on `style.animal == Animal::Picture` to call `draw_sticker(...)` instead of `build_rig` + `draw(...)`.

- [ ] **Step 4: Run selftest and clippy to verify pass**

Run: `cargo clippy --all-targets && cargo run -- --selftest`
Expected: zero warnings, `RESULT PASS`.

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock src/render.rs src/main.rs src/studio.rs src/selftest.rs
git commit -m "feat(render): render Animal::Picture emoji and WIC image stickers with outline"
```

---

### Task 8: Multi-Monitor Yarn Bounds, Shader/Idle Optimization & D3D11 Device-Lost Recovery

**Files:**
- Modify: `src/platform.rs` (add `pub fn monitor_rects() -> Vec<RECT>`)
- Modify: `src/yarn.rs` (multi-monitor clamping/bounce + DPI-scaled ball size)
- Modify: `src/cat.hlsl` (early-out exterior pixel check before 4x supersample)
- Modify: `src/render.rs` (D3D11 device-lost check + `recreate_device()`)
- Modify: `src/main.rs:365-385`, `src/main.rs:450-460` (`Idle`/`Sit` calm throttling)
- Test: `src/selftest.rs`

**Interfaces:**
- Consumes: `EnumDisplayMonitors`, `ID3D11Device::GetDeviceRemovedReason`, `Yarn::step_physics`.
- Produces:
  - `pub fn clamp_to_monitors(x: f64, y: f64, vx: f64, vy: f64, r: f64, monitors: &[(f64, f64, f64, f64)]) -> (f64, f64, f64, f64)` in `src/yarn.rs`
  - `pub fn monitor_rects() -> Vec<RECT>` in `src/platform.rs`
  - `Renderer::check_device_lost(&mut self) -> bool` (auto-recreates D3D11 device/targets if removed)

- [ ] **Step 1: Write failing tests in `src/selftest.rs`**

```rust
    // Irregular dual-monitor yarn clamping prevents entering dead-space corner while allowing shared-edge crossing
    let mons = [(0.0, 0.0, 1920.0, 1080.0), (1920.0, 300.0, 3200.0, 1080.0)];
    // Ball tries to enter dead zone at x=1950, y=100 (above monitor 2's top=300)
    let (cx1, cy1, cvx1, _cvy1) = crate::yarn::clamp_to_monitors(1950.0, 100.0, 200.0, 0.0, 20.0, &mons);
    check("yarn blocked from multi-monitor dead space", cx1 <= 1900.0 && cvx1 <= 0.0 && (20.0..=1060.0).contains(&cy1), &mut ok);
    // Ball crosses shared edge at x=1950, y=600 (valid on monitor 2)
    let (cx2, cy2, cvx2, _cvy2) = crate::yarn::clamp_to_monitors(1950.0, 600.0, 200.0, 0.0, 20.0, &mons);
    check("yarn crosses shared monitor edge", (cx2 - 1950.0).abs() < 1.0 && (cy2 - 600.0).abs() < 1.0 && cvx2 > 0.0, &mut ok);
```

- [ ] **Step 2: Run selftest to verify it fails**

Run: `cargo run -- --selftest`
Expected: FAIL (`clamp_to_monitors` not found).

- [ ] **Step 3: Implement multi-monitor yarn clamping, HLSL exterior early-out, calm Idle/Sit throttling & D3D11 device-lost recovery**

- In `src/platform.rs`: add `pub fn monitor_rects() -> Vec<RECT>` using `EnumDisplayMonitors` (fallback to primary `work_area(0, 0)` if empty).
- In `src/yarn.rs`:
  - Implement `pub fn clamp_to_monitors(x, y, vx, vy, r, monitors)` checking if `(x, y)` lies inside any monitor padded inward by `r` on exposed edges (an edge is exposed if no neighboring monitor covers the adjacent point); if outside all monitors, clamp to the nearest valid monitor rect and reflect the outward velocity component (`* 0.78`).
  - Use `platform::monitor_rects()` in `Yarn::step()` and scale visual ball radius smoothly with current monitor DPI on `toss()` / monitor change.
- In `src/cat.hlsl`:
  - After the primitive loop in `shade(float2 at)`, if `D > u.p1.y + 4.0 && S > 12.0` return `float4(0, 0, 0, 0)` immediately (skipping all pattern/face/lighting math for empty background pixels!).
  - In `fs()`: skip 4x supersampling when `c.a < 0.002 && max(e.x, max(e.y, e.z)) < 0.06` (already cheap, and exterior pixels now short-circuit inside `shade`).
- In `src/render.rs`:
  - Add `recreate_device(&mut self)` (factored from `Renderer::new()`) and `pub fn check_device_lost(&mut self) -> bool`: if `self.device.GetDeviceRemovedReason().is_err()`, recreate D3D11 device/shaders/buffers/targets and return `true`. Call it when `Map` fails in `draw()`.
- In `src/main.rs`:
  - Extend `calm` draw throttling: allow `calm` during `Act::Sit | Act::Sleep` (50ms interval) AND during stationary `Act::Idle` when `self.follower.idle > 0.6 && !self.follower.anim.meow_active()` (33ms interval).
  - Extend main-loop sleep rate (`1.0 / 30.0`): trigger when `!studio::is_open() && (!enabled || matches!(act, Act::Sleep | Act::Sit))`.

- [ ] **Step 4: Run full verification (clippy, selftest, release build)**

Run: `cargo clippy --all-targets && cargo run -- --selftest && cargo build --release`
Expected: zero warnings, all selftests `RESULT PASS`, release binary builds cleanly.

- [ ] **Step 5: Commit**

```bash
git add src/platform.rs src/yarn.rs src/cat.hlsl src/render.rs src/main.rs src/selftest.rs
git commit -m "perf(render,yarn): multi-monitor yarn bounds, shader/idle optimization, and D3D11 device-lost recovery"
```
