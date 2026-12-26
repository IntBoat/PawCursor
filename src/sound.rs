use crate::model::Animal;
use crate::pose::Act;
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FLAGS, SND_MEMORY, SND_NODEFAULT};
use windows::core::PCWSTR;

const SR: u32 = 22_050;

struct AudioWorker {
    pending: Mutex<Option<(Cue, u8)>>,
    cv: Condvar,
}

static WORKER: OnceLock<Arc<AudioWorker>> = OnceLock::new();
static LAST_CUE: OnceLock<Mutex<Option<(Cue, Instant)>>> = OnceLock::new();

pub fn cue_cooldown(cue: Cue) -> Duration {
    match cue {
        Cue::Roll => Duration::from_millis(450),
        Cue::Tap | Cue::Tap2 => Duration::from_millis(30),
        Cue::Voice(_, true) => Duration::from_millis(550),
        Cue::Voice(_, false) => Duration::from_millis(320),
        _ => Duration::from_millis(120),
    }
}

pub fn should_play(last: Option<(Cue, Instant)>, cue: Cue, now: Instant) -> bool {
    match last {
        Some((prev, at)) if prev == cue => now.saturating_duration_since(at) >= cue_cooldown(cue),
        _ => true,
    }
}

fn worker() -> &'static Arc<AudioWorker> {
    WORKER.get_or_init(|| {
        let state = Arc::new(AudioWorker {
            pending: Mutex::new(None),
            cv: Condvar::new(),
        });
        let bg = Arc::clone(&state);
        let _ = std::thread::Builder::new()
            .name("paw-audio".into())
            .spawn(move || {
                let mut raw_cache: HashMap<Cue, Arc<Vec<f32>>> = HashMap::new();
                let mut cache: Vec<(Cue, u8, Arc<Vec<u8>>)> = Vec::new();
                let mut active: Option<Arc<Vec<u8>>> = None;
                loop {
                    let next = {
                        let mut guard = bg.pending.lock().unwrap();
                        while guard.is_none() {
                            guard = bg.cv.wait(guard).unwrap();
                        }
                        guard.take()
                    };
                    let Some((cue, vol_key)) = next else { continue };
                    let wav = if let Some((_, _, hit)) = cache.iter().find(|(c, v, _)| *c == cue && *v == vol_key) {
                        Arc::clone(hit)
                    } else {
                        let raw = raw_cache
                            .entry(cue)
                            .or_insert_with(|| Arc::new(render_samples(cue)));
                        let built = Arc::new(synthesize_from_samples(raw, vol_key as f64 / 100.0));
                        if cache.len() >= 16 { cache.remove(0); }
                        cache.push((cue, vol_key, Arc::clone(&built)));
                        built
                    };
                    unsafe {
                        // Stop synchronously on the worker thread so WinMM finishes reading `active` before drop.
                        let _ = PlaySoundW(PCWSTR::null(), None, SND_FLAGS(0));
                        let buf = active.insert(wav);
                        let _ = PlaySoundW(
                            PCWSTR(buf.as_ptr() as *const u16),
                            None,
                            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
                        );
                    }
                }
            });
        state
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    Tap,
    Tap2,
    Roll,
    Purr,
    Fall,
    Voice(Animal, bool),
}

impl Cue {
    pub fn from_act(act: Act, animal: Animal) -> Option<Self> {
        match act {
            Act::LeftPaw | Act::RightPaw => Some(Cue::Tap),
            Act::BothPaws => Some(Cue::Tap2),
            Act::Fall => Some(Cue::Fall),
            Act::Purr => Some(Cue::Purr),
            Act::Roll => Some(Cue::Roll),
            Act::Meow => Some(Cue::Voice(animal, true)),
            _ => None,
        }
    }
}

#[inline]
fn midi_hz(note: f32) -> f32 {
    440.0 * 2.0f32.powf((note - 69.0) / 12.0)
}

#[inline]
fn env_ad(t: f32, att: f32, dur: f32, dec: f32) -> f32 {
    if t < 0.0 || t >= dur { return 0.0; }
    let a = if att > 0.0 { (t / att).min(1.0) } else { 1.0 };
    let tail = ((dur - t) / 0.015).min(1.0);
    a * tail * (-t / dec).exp()
}

fn next_noise(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((*seed >> 8) as f32 / 8_388_608.0) - 1.0
}

fn render_samples(cue: Cue) -> Vec<f32> {
    let dur = match cue {
        Cue::Tap => 0.055,
        Cue::Tap2 => 0.075,
        Cue::Roll => 0.48,
        Cue::Purr => 1.20,
        Cue::Fall => 1.05,
        Cue::Voice(Animal::Cat, _) => 0.52,
        Cue::Voice(Animal::Fox, _) => 0.44,
        Cue::Voice(Animal::Bunny, _) => 0.36,
        Cue::Voice(Animal::Bear, _) => 0.60,
        Cue::Voice(Animal::Dog, _) => 0.46,
        Cue::Voice(Animal::Picture, _) => 0.32,
    };
    let n = (dur * SR as f32).round() as usize;
    let mut out = vec![0.0f32; n];
    let sr = SR as f32;
    let mut ph = 0.0f32;
    let mut ph2 = 0.0f32;
    let mut seed = 0x51A7_93F1u32;
    let mut lp = 0.0f32;

    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / sr;
        let u = t / dur;
        let n_raw = next_noise(&mut seed);
        lp += (n_raw - lp) * 0.22;

        *slot = match cue {
            Cue::Tap => {
                let f = 420.0 * (1.0 - 0.58 * u) + 80.0 * (-t * 70.0).exp();
                ph += TAU * f / sr;
                let thump = ph.sin() * env_ad(t, 0.002, dur, 0.018);
                let click = lp * env_ad(t, 0.001, 0.014, 0.005) * 0.45;
                (thump + click) * 0.65
            }
            Cue::Tap2 => {
                let f = 330.0 * (1.0 - 0.60 * u) + 70.0 * (-t * 55.0).exp();
                ph += TAU * f / sr;
                let thump = (ph.sin() + 0.28 * (2.0 * ph).sin()) * env_ad(t, 0.002, dur, 0.024);
                let click = lp * env_ad(t, 0.001, 0.018, 0.007) * 0.4;
                (thump + click) * 0.68
            }
            Cue::Roll => {
                let arc = (u * std::f32::consts::PI).sin();
                let f = 310.0 + 250.0 * arc + 22.0 * (TAU * 11.0 * t).sin();
                ph += TAU * f / sr;
                let ripple = 0.65 + 0.35 * (TAU * 10.5 * t).sin();
                (ph.sin() + 0.22 * (2.0 * ph).sin()) * ripple * env_ad(t, 0.02, dur, 0.32) * 0.45
            }
            Cue::Purr => {
                let f = 132.0 + 6.0 * (TAU * 2.2 * t).sin();
                ph += TAU * f / sr;
                ph2 += TAU * 26.0 / sr;
                let motor = 0.55 + 0.45 * ph2.sin();
                let breath = 0.45 + 0.55 * (u * std::f32::consts::PI).sin();
                let tone = ph.sin() * 0.65 + (2.0 * ph).sin() * 0.25 + (3.0 * ph).sin() * 0.1 + lp * 0.12;
                tone * motor * breath * 0.36
            }
            Cue::Fall => {
                if t < 0.68 {
                    let k = t / 0.68;
                    let f = 760.0 * (1.0 - 0.66 * k) + 38.0 * (TAU * 14.0 * t).sin();
                    ph += TAU * f / sr;
                    (ph.sin() + 0.2 * (2.0 * ph).sin()) * env_ad(t, 0.015, 0.68, 0.48) * 0.42
                } else {
                    let lt = t - 0.68;
                    let f = 210.0 * (-lt * 5.0).exp() + 72.0;
                    ph2 += TAU * f / sr;
                    (ph2.sin() + 0.3 * (2.0 * ph2).sin() + lp * 0.25) * env_ad(lt, 0.004, 0.37, 0.11) * 0.58
                }
            }
            Cue::Voice(Animal::Cat, loud) => {
                // Cute rising-then-falling "meow" MIDI contour (D5 -> G#5 -> C5; gentler when soft)
                let rise = if loud { 6.0 } else { 3.5 };
                let drop = if loud { 8.0 } else { 5.0 };
                let note = if u < 0.35 {
                    74.0 + rise * (u / 0.35)
                } else {
                    (74.0 + rise) - drop * ((u - 0.35) / 0.65)
                };
                let vib = if loud { 7.0 } else { 3.5 };
                let f = midi_hz(note) + vib * (TAU * 6.5 * t).sin();
                ph += TAU * f / sr;
                let tone = ph.sin() * 0.62 + (2.0 * ph).sin() * 0.28 + (3.0 * ph).sin() * 0.12;
                let v_gain = if loud { 1.0 } else { 0.68 };
                tone * env_ad(t, 0.035, dur, 0.30) * 0.55 * v_gain
            }
            Cue::Voice(Animal::Fox, loud) => {
                // Two quick playful yips
                let (lt, len) = if t < 0.19 { (t, 0.16) } else { (t - 0.23, 0.19) };
                let k = (lt / len).clamp(0.0, 1.0);
                let span = if loud { 1.0 } else { 0.65 };
                let f = midi_hz(79.0 + (8.0 * k - 3.0 * k * k) * span);
                ph += TAU * f / sr;
                let v_gain = if loud { 1.0 } else { 0.68 };
                (ph.sin() + 0.32 * (2.0 * ph).sin()) * env_ad(lt, 0.012, len, 0.085) * 0.48 * v_gain
            }
            Cue::Voice(Animal::Bunny, loud) => {
                // Two delicate high squeaks
                let (lt, len) = if t < 0.16 { (t, 0.13) } else { (t - 0.19, 0.15) };
                let k = (lt / len).clamp(0.0, 1.0);
                let span = if loud { 1.0 } else { 0.65 };
                let f = midi_hz(86.0 + 6.0 * span * (k * std::f32::consts::PI).sin());
                ph += TAU * f / sr;
                let v_gain = if loud { 1.0 } else { 0.68 };
                (ph.sin() + 0.15 * (2.0 * ph).sin()) * env_ad(lt, 0.008, len, 0.075) * 0.36 * v_gain
            }
            Cue::Voice(Animal::Bear, loud) => {
                // Warm low bear humm/grr
                let span = if loud { 1.0 } else { 0.6 };
                let f = midi_hz(48.0 - 4.0 * span * u);
                ph += TAU * f / sr;
                ph2 += TAU * 32.0 / sr;
                let rumble = 0.72 + 0.28 * ph2.sin();
                let tone = ph.sin() * 0.6 + (2.0 * ph).sin() * 0.28 + (3.0 * ph).sin() * 0.14 + lp * 0.15;
                let v_gain = if loud { 1.0 } else { 0.68 };
                tone * rumble * env_ad(t, 0.04, dur, 0.34) * 0.55 * v_gain
            }
            Cue::Voice(Animal::Dog, loud) => {
                // Friendly double "arf-arf"
                let (lt, len) = if t < 0.20 { (t, 0.17) } else { (t - 0.24, 0.20) };
                let k = (lt / len).clamp(0.0, 1.0);
                let span = if loud { 1.0 } else { 0.6 };
                let f = midi_hz(66.0 - 8.0 * span * k);
                ph += TAU * f / sr;
                let tone = ph.sin() * 0.58 + (2.0 * ph).sin() * 0.30 + (3.0 * ph).sin() * 0.12 + lp * 0.22 * (-lt * 25.0).exp();
                let v_gain = if loud { 1.0 } else { 0.68 };
                tone * env_ad(lt, 0.008, len, 0.075) * 0.55 * v_gain
            }
            Cue::Voice(Animal::Picture, loud) => {
                // Cheerful two-note chime (E5 -> A5 loud, E5 -> G5 soft)
                let (lt, len, note) = if t < 0.13 {
                    (t, 0.13, 76.0)
                } else {
                    (t - 0.13, 0.19, if loud { 81.0 } else { 79.0 })
                };
                ph += TAU * midi_hz(note) / sr;
                let bell = ph.sin() * 0.72 + (2.0 * ph).sin() * 0.22 + (3.0 * ph).sin() * 0.08;
                let v_gain = if loud { 1.0 } else { 0.68 };
                bell * env_ad(lt, 0.005, len, 0.09) * 0.46 * v_gain
            }
        };
    }
    out
}

fn synthesize_from_samples(samples: &[f32], volume: f64) -> Vec<u8> {
    let gain = volume.clamp(0.0, 1.0) as f32;
    let data_bytes = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&SR.to_le_bytes());
    wav.extend_from_slice(&(SR * 2).to_le_bytes()); // byte rate
    wav.extend_from_slice(&2u16.to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        let v = (s * gain).tanh();
        let i = (v * i16::MAX as f32).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        wav.extend_from_slice(&i.to_le_bytes());
    }
    wav
}

pub fn synthesize(cue: Cue, volume: f64) -> Vec<u8> {
    synthesize_from_samples(&render_samples(cue), volume)
}

fn play_cue(cue: Cue, enabled: bool, volume: f64) {
    if !enabled || volume <= 0.0 { return; }
    let now = Instant::now();
    {
        let mut last = LAST_CUE.get_or_init(|| Mutex::new(None)).lock().unwrap();
        if !should_play(*last, cue, now) {
            return;
        }
        *last = Some((cue, now));
    }
    let vol_key = (volume.clamp(0.0, 1.0) * 100.0).round() as u8;
    let w = worker();
    *w.pending.lock().unwrap() = Some((cue, vol_key));
    w.cv.notify_one();
}

pub fn play(act: Act, animal: Animal, enabled: bool, volume: f64) {
    let Some(cue) = Cue::from_act(act, animal) else { return };
    play_cue(cue, enabled, volume);
}

pub fn play_voice(animal: Animal, loud: bool, enabled: bool, volume: f64) {
    play_cue(Cue::Voice(animal, loud), enabled, volume);
}
