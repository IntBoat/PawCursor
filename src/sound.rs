use crate::model::Animal;
use crate::pose::Act;
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex, OnceLock};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::core::PCWSTR;

const SR: u32 = 22_050;
type SoundCache = Vec<(Cue, u8, Arc<Vec<u8>>)>;
static ACTIVE: OnceLock<Mutex<Option<Arc<Vec<u8>>>>> = OnceLock::new();
static CACHE: OnceLock<Mutex<SoundCache>> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Tap,
    Tap2,
    Roll,
    Purr,
    Fall,
    Voice(Animal),
}

impl Cue {
    pub fn from_act(act: Act, animal: Animal) -> Option<Self> {
        match act {
            Act::LeftPaw | Act::RightPaw => Some(Cue::Tap),
            Act::BothPaws => Some(Cue::Tap2),
            Act::Fall => Some(Cue::Fall),
            Act::Purr => Some(Cue::Purr),
            Act::Roll => Some(Cue::Roll),
            Act::Meow => Some(Cue::Voice(animal)),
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
        Cue::Voice(Animal::Cat) => 0.52,
        Cue::Voice(Animal::Fox) => 0.44,
        Cue::Voice(Animal::Bunny) => 0.36,
        Cue::Voice(Animal::Bear) => 0.60,
        Cue::Voice(Animal::Dog) => 0.46,
        Cue::Voice(Animal::Picture) => 0.32,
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
            Cue::Voice(Animal::Cat) => {
                // Cute rising-then-falling "meow" MIDI contour (D5 -> G#5 -> C5)
                let note = if u < 0.35 {
                    74.0 + 6.0 * (u / 0.35)
                } else {
                    80.0 - 8.0 * ((u - 0.35) / 0.65)
                };
                let f = midi_hz(note) + 7.0 * (TAU * 6.5 * t).sin();
                ph += TAU * f / sr;
                let tone = ph.sin() * 0.62 + (2.0 * ph).sin() * 0.28 + (3.0 * ph).sin() * 0.12;
                tone * env_ad(t, 0.035, dur, 0.30) * 0.55
            }
            Cue::Voice(Animal::Fox) => {
                // Two quick playful yips
                let (lt, len) = if t < 0.19 { (t, 0.16) } else { (t - 0.23, 0.19) };
                let k = (lt / len).clamp(0.0, 1.0);
                let f = midi_hz(79.0 + 8.0 * k - 3.0 * k * k);
                ph += TAU * f / sr;
                (ph.sin() + 0.32 * (2.0 * ph).sin()) * env_ad(lt, 0.012, len, 0.085) * 0.48
            }
            Cue::Voice(Animal::Bunny) => {
                // Two delicate high squeaks
                let (lt, len) = if t < 0.16 { (t, 0.13) } else { (t - 0.19, 0.15) };
                let k = (lt / len).clamp(0.0, 1.0);
                let f = midi_hz(86.0 + 6.0 * (k * std::f32::consts::PI).sin());
                ph += TAU * f / sr;
                (ph.sin() + 0.15 * (2.0 * ph).sin()) * env_ad(lt, 0.008, len, 0.075) * 0.36
            }
            Cue::Voice(Animal::Bear) => {
                // Warm low bear humm/grr
                let f = midi_hz(48.0 - 4.0 * u);
                ph += TAU * f / sr;
                ph2 += TAU * 32.0 / sr;
                let rumble = 0.72 + 0.28 * ph2.sin();
                let tone = ph.sin() * 0.6 + (2.0 * ph).sin() * 0.28 + (3.0 * ph).sin() * 0.14 + lp * 0.15;
                tone * rumble * env_ad(t, 0.04, dur, 0.34) * 0.55
            }
            Cue::Voice(Animal::Dog) => {
                // Friendly double "arf-arf"
                let (lt, len) = if t < 0.20 { (t, 0.17) } else { (t - 0.24, 0.20) };
                let k = (lt / len).clamp(0.0, 1.0);
                let f = midi_hz(66.0 - 8.0 * k);
                ph += TAU * f / sr;
                let tone = ph.sin() * 0.58 + (2.0 * ph).sin() * 0.30 + (3.0 * ph).sin() * 0.12 + lp * 0.22 * (-lt * 25.0).exp();
                tone * env_ad(lt, 0.008, len, 0.075) * 0.55
            }
            Cue::Voice(Animal::Picture) => {
                // Cheerful two-note chime (E5 -> A5)
                let (lt, len, note) = if t < 0.13 { (t, 0.13, 76.0) } else { (t - 0.13, 0.19, 81.0) };
                ph += TAU * midi_hz(note) / sr;
                let bell = ph.sin() * 0.72 + (2.0 * ph).sin() * 0.22 + (3.0 * ph).sin() * 0.08;
                bell * env_ad(lt, 0.005, len, 0.09) * 0.46
            }
        };
    }
    out
}

pub fn synthesize(cue: Cue, volume: f64) -> Vec<u8> {
    let gain = volume.clamp(0.0, 1.0) as f32;
    let samples = render_samples(cue);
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
    for s in samples {
        let v = (s * gain).tanh();
        let i = (v * i16::MAX as f32).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        wav.extend_from_slice(&i.to_le_bytes());
    }
    wav
}

pub fn play(act: Act, animal: Animal, enabled: bool, volume: f64) {
    if !enabled || volume <= 0.0 { return; }
    let Some(cue) = Cue::from_act(act, animal) else { return };
    let vol_key = (volume.clamp(0.0, 1.0) * 100.0).round() as u8;
    let wav = {
        let mut cache = CACHE.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap();
        if let Some((_, _, hit)) = cache.iter().find(|(c, v, _)| *c == cue && *v == vol_key) {
            Arc::clone(hit)
        } else {
            let built = Arc::new(synthesize(cue, vol_key as f64 / 100.0));
            if cache.len() >= 16 { cache.remove(0); }
            cache.push((cue, vol_key, Arc::clone(&built)));
            built
        }
    };
    let slot = ACTIVE.get_or_init(|| Mutex::new(None));
    let mut guard = slot.lock().unwrap();
    unsafe {
        // Stop any in-flight async playback before replacing the memory buffer.
        let _ = PlaySoundW(PCWSTR::null(), None, SND_ASYNC);
        *guard = Some(wav);
        if let Some(buf) = guard.as_ref() {
            let _ = PlaySoundW(PCWSTR(buf.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
        }
    }
}
