use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static RNG_STATE: AtomicU64 = AtomicU64::new(0);

pub fn rand_u64() -> u64 {
    let mut s = RNG_STATE.load(Ordering::Relaxed);
    if s == 0 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        s = nanos ^ ((std::process::id() as u64) << 32) ^ 0xA076_1D64_78BD_642F;
        if s == 0 { s = 1; }
    }
    let next = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
    RNG_STATE.store(next, Ordering::Relaxed);
    let mut z = next;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub fn rand_f64(lo: f64, hi: f64) -> f64 {
    let u = (rand_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64));
    lo + u * (hi - lo)
}

pub fn rand_f32(lo: f32, hi: f32) -> f32 {
    rand_f64(lo as f64, hi as f64) as f32
}

pub fn rand_usize(n: usize) -> usize {
    if n <= 1 { 0 } else { (rand_u64() as usize) % n }
}

pub fn rand_bool() -> bool {
    (rand_u64() & 1) != 0
}

pub fn new_id() -> String {
    let a = rand_u64();
    let b = rand_u64();
    let mut out = String::with_capacity(36);
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let bytes = [a.to_le_bytes(), b.to_le_bytes()].concat();
    for (i, &byte) in bytes.iter().enumerate() {
        if matches!(i, 4 | 6 | 8 | 10) { out.push('-'); }
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0xf) as usize] as char);
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Animal {
    Cat,
    Fox,
    Bunny,
    Bear,
    Dog,
    Picture,
}

impl Animal {
    pub const ALL: [Animal; 6] = [
        Animal::Cat,
        Animal::Fox,
        Animal::Bunny,
        Animal::Bear,
        Animal::Dog,
        Animal::Picture,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Animal::Cat => "MEOW!",
            Animal::Fox => "YIP!",
            Animal::Bunny => "SQUEAK!",
            Animal::Bear => "ROAR!",
            Animal::Dog => "WOOF!",
            Animal::Picture => "HEY!",
        }
    }

    pub fn index(self) -> usize {
        match self {
            Animal::Cat => 0,
            Animal::Fox => 1,
            Animal::Bunny => 2,
            Animal::Bear => 3,
            Animal::Dog => 4,
            Animal::Picture => 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Pattern {
    Solid = 0,
    Tabby = 1,
    Tuxedo = 2,
    Patches = 3,
    Points = 4,
    Spots = 5,
}

impl Pattern {
    pub const ALL: [Pattern; 6] = [
        Pattern::Solid,
        Pattern::Tabby,
        Pattern::Tuxedo,
        Pattern::Patches,
        Pattern::Points,
        Pattern::Spots,
    ];

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Pattern::Solid),
            1 => Some(Pattern::Tabby),
            2 => Some(Pattern::Tuxedo),
            3 => Some(Pattern::Patches),
            4 => Some(Pattern::Points),
            5 => Some(Pattern::Spots),
            _ => Option::None,
        }
    }
}

impl Serialize for Pattern {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(*self as u8)
    }
}

impl<'de> Deserialize<'de> for Pattern {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = u8::deserialize(d)?;
        Pattern::from_u8(v).ok_or_else(|| serde::de::Error::custom("invalid pattern"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accessory {
    None,
    Collar,
    Bow,
    Santa,
}

impl Accessory {
    pub const ALL: [Accessory; 4] = [
        Accessory::None,
        Accessory::Collar,
        Accessory::Bow,
        Accessory::Santa,
    ];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Style {
    pub id: String,
    pub name: String,
    pub animal: Animal,
    pub pattern: Pattern,
    pub fur: String,
    pub fur2: String,
    pub eye: String,
    pub pupil: String,
    pub pupil_size: f32,
    pub eye_size: f32,
    pub outline: String,
    pub outline_width: f32,
    pub inner: String,
    pub nose: bool,
    pub accent: String,
    pub accessory: Accessory,
    pub accessory_color: String,
    pub chub: f32,
    pub head: f32,
    pub ears: f32,
    pub tail: f32,
    pub fluff: f32,
    pub word: String,
    pub emoji: String,
    pub image_file: Option<String>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            id: new_id(),
            name: "Midnight".to_string(),
            animal: Animal::Cat,
            pattern: Pattern::Solid,
            fur: "050505".to_string(),
            fur2: "2A2A2A".to_string(),
            eye: "EAB73C".to_string(),
            pupil: "050505".to_string(),
            pupil_size: 0.68,
            eye_size: 1.0,
            outline: "F6F6F3".to_string(),
            outline_width: 1.0,
            inner: "161616".to_string(),
            nose: false,
            accent: "E5B437".to_string(),
            accessory: Accessory::None,
            accessory_color: "D8392F".to_string(),
            chub: 1.0,
            head: 1.0,
            ears: 1.0,
            tail: 1.0,
            fluff: 1.0,
            word: "MEOW!".to_string(),
            emoji: "🐸".to_string(),
            image_file: None,
        }
    }
}

impl Style {
    pub fn builtins() -> &'static [Style] {
        static BUILTINS: std::sync::OnceLock<Vec<Style>> = std::sync::OnceLock::new();
        BUILTINS.get_or_init(|| {
            let base = Style::default();
            vec![
            Style { id: "midnight".into(), ..base.clone() },
            Style {
                id: "marmalade".into(),
                name: "Marmalade".into(),
                pattern: Pattern::Tabby,
                fur: "F08C2E".into(),
                fur2: "B9531A".into(),
                eye: "FFFFFF".into(),
                pupil: "1A1210".into(),
                pupil_size: 0.84,
                inner: "F6B07A".into(),
                nose: false,
                ..base.clone()
            },
            Style {
                id: "tuxedo".into(),
                name: "Tuxedo".into(),
                pattern: Pattern::Tuxedo,
                fur: "17181C".into(),
                fur2: "FBFAF6".into(),
                eye: "8CCB5E".into(),
                pupil: "0B0B0B".into(),
                pupil_size: 0.7,
                outline: "D9DCE3".into(),
                inner: "E9A7A7".into(),
                nose: true,
                accessory: Accessory::Bow,
                ..base.clone()
            },
            Style {
                id: "calico".into(),
                name: "Calico".into(),
                pattern: Pattern::Patches,
                fur: "FBF5EA".into(),
                fur2: "E58A3A".into(),
                eye: "5B9E6B".into(),
                pupil: "171310".into(),
                pupil_size: 0.74,
                outline: "C9BBA6".into(),
                inner: "F2B6AC".into(),
                nose: true,
                ..base.clone()
            },
            Style {
                id: "siamese".into(),
                name: "Siamese".into(),
                pattern: Pattern::Points,
                fur: "EFE2CC".into(),
                fur2: "4A382F".into(),
                eye: "6FB6E8".into(),
                pupil: "14202B".into(),
                pupil_size: 0.62,
                inner: "6B5145".into(),
                nose: false,
                ..base.clone()
            },
            Style {
                id: "smoke".into(),
                name: "Smoke".into(),
                pattern: Pattern::Tabby,
                fur: "8E97A3".into(),
                fur2: "59626F".into(),
                eye: "F2D24B".into(),
                pupil: "15181C".into(),
                pupil_size: 0.66,
                inner: "C8A3A6".into(),
                nose: true,
                accessory: Accessory::Collar,
                chub: 1.1,
                ..base.clone()
            },
            Style {
                id: "fox".into(),
                name: "Fox".into(),
                animal: Animal::Fox,
                pattern: Pattern::Tuxedo,
                fur: "E2642B".into(),
                fur2: "FFF6EA".into(),
                eye: "2A1712".into(),
                pupil: "1A0E0A".into(),
                pupil_size: 0.9,
                eye_size: 0.85,
                inner: "3A2019".into(),
                nose: true,
                ears: 1.05,
                tail: 1.05,
                fluff: 2.6,
                word: "YIP!".into(),
                ..base.clone()
            },
            Style {
                id: "bunny".into(),
                name: "Bunny".into(),
                animal: Animal::Bunny,
                pattern: Pattern::Solid,
                fur: "FFF9F3".into(),
                fur2: "F3DCD3".into(),
                eye: "3A2B2B".into(),
                pupil: "241919".into(),
                pupil_size: 0.9,
                outline: "D9C6BF".into(),
                inner: "F6B8BE".into(),
                nose: true,
                accent: "F08CA0".into(),
                word: "SQUEAK!".into(),
                ..base.clone()
            },
            Style {
                id: "bear".into(),
                name: "Bear".into(),
                animal: Animal::Bear,
                pattern: Pattern::Solid,
                fur: "8A5A3A".into(),
                fur2: "D9B48C".into(),
                eye: "20130C".into(),
                pupil: "160C07".into(),
                pupil_size: 0.9,
                eye_size: 0.8,
                inner: "D9B48C".into(),
                nose: true,
                chub: 1.18,
                word: "ROAR!".into(),
                ..base.clone()
            },
            Style {
                id: "puppy".into(),
                name: "Puppy".into(),
                animal: Animal::Dog,
                pattern: Pattern::Patches,
                fur: "FFF4E2".into(),
                fur2: "A86A3D".into(),
                eye: "2A1B12".into(),
                pupil: "1B110B".into(),
                pupil_size: 0.9,
                outline: "CDB79C".into(),
                inner: "A86A3D".into(),
                nose: true,
                accessory: Accessory::Collar,
                accessory_color: "3E8EDE".into(),
                word: "WOOF!".into(),
                ..base.clone()
            },
            Style {
                id: "santa".into(),
                name: "Santa Paws".into(),
                fur: "050505".into(),
                accessory: Accessory::Santa,
                ..base.clone()
            },
            Style {
                id: "frog".into(),
                name: "Emoji".into(),
                animal: Animal::Picture,
                word: "RIBBIT!".into(),
                emoji: "🐸".into(),
                ..base
            },
            ]
        })
    }

    pub fn is_builtin(&self) -> bool {
        matches!(
            self.id.as_str(),
            "midnight"
                | "marmalade"
                | "tuxedo"
                | "calico"
                | "siamese"
                | "smoke"
                | "fox"
                | "bunny"
                | "bear"
                | "puppy"
                | "santa"
                | "frog"
        )
    }

    pub fn random() -> Style {
        const NAMES: [&str; 10] = [
            "Biscuit", "Pixel", "Mochi", "Noodle", "Waffles", "Pickle", "Comet", "Olive", "Tofu",
            "Ziggy",
        ];
        const ANIMALS: [Animal; 7] = [
            Animal::Cat,
            Animal::Cat,
            Animal::Cat,
            Animal::Fox,
            Animal::Bunny,
            Animal::Bear,
            Animal::Dog,
        ];
        let mut s = Style::default();
        s.id = new_id();
        s.name = NAMES[rand_usize(NAMES.len())].to_string();
        s.animal = ANIMALS[rand_usize(ANIMALS.len())];
        s.word = s.animal.word().to_string();
        s.pattern = Pattern::ALL[rand_usize(Pattern::ALL.len())];
        let h = rand_f32(0.0, 1.0);
        let dark = rand_bool();
        s.fur = hsv_to_hex(
            h,
            rand_f32(0.15, 0.7),
            if dark { rand_f32(0.1, 0.35) } else { rand_f32(0.75, 1.0) },
        );
        s.fur2 = hsv_to_hex(
            h + rand_f32(-0.08, 0.08),
            rand_f32(0.2, 0.7),
            if dark { rand_f32(0.6, 1.0) } else { rand_f32(0.3, 0.6) },
        );
        s.eye = hsv_to_hex(h + 0.5, 0.65, 0.95);
        s.pupil = "101010".to_string();
        s.pupil_size = rand_f32(0.6, 0.85);
        s.inner = hsv_to_hex(0.98, 0.3, 0.92);
        s.nose = rand_bool();
        s.accent = s.eye.clone();
        s.accessory = Accessory::ALL[rand_usize(Accessory::ALL.len())];
        s.accessory_color = hsv_to_hex(h + 0.35, 0.75, 0.85);
        s.chub = rand_f32(0.88, 1.22);
        s.head = rand_f32(0.9, 1.15);
        s.ears = rand_f32(0.8, 1.25);
        s.tail = rand_f32(0.7, 1.2);
        s.fluff = if s.animal == Animal::Fox {
            2.4
        } else {
            rand_f32(0.9, 1.9)
        };
        s
    }
}

pub fn hex_to_rgba(hex: &str) -> [f32; 4] {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    [
        ((v >> 16) & 255) as f32 / 255.0,
        ((v >> 8) & 255) as f32 / 255.0,
        (v & 255) as f32 / 255.0,
        1.0,
    ]
}

pub fn hex_to_colorref(hex: &str) -> u32 {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    let r = (v >> 16) & 255;
    let g = (v >> 8) & 255;
    let b = v & 255;
    r | (g << 8) | (b << 16)
}

pub fn colorref_to_hex(c: u32) -> String {
    let r = c & 255;
    let g = (c >> 8) & 255;
    let b = (c >> 16) & 255;
    format!("{r:02X}{g:02X}{b:02X}")
}

pub fn hsv_to_hex(h: f32, s: f32, v: f32) -> String {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    let u = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("{:02X}{:02X}{:02X}", u(r), u(g), u(b))
}

pub fn store_folder() -> PathBuf {
    if let Some(t) = std::env::var_os("PAWCURSOR_DIR").or_else(|| std::env::var_os("CATCURSOR_DIR")) {
        let p = PathBuf::from(t);
        let _ = std::fs::create_dir_all(&p);
        return p;
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let p = base.join("PawCursor");
    if !p.exists() {
        let _ = std::fs::create_dir_all(&p);
        let legacy = base.join("Cat Cursor");
        for file in ["settings.json", "styles.json"] {
            let src = legacy.join(file);
            if src.exists() { let _ = std::fs::copy(src, p.join(file)); }
        }
    }
    p
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub selected: String,
    pub enabled: bool,
    pub size: f64,
    pub opacity: f64,
    pub hide_pointer: bool,
    pub show_dot: bool,
    pub hide_typing: bool,
    pub follow_caret: bool,
    pub naps: bool,
    pub sounds: bool,
    pub sound_volume: f64,
    pub run_speed: f64,
    pub lang: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            selected: "midnight".to_string(),
            enabled: true,
            size: 72.0,
            opacity: 1.0,
            hide_pointer: true,
            show_dot: true,
            hide_typing: false,
            follow_caret: false,
            naps: true,
            sounds: true,
            sound_volume: 0.5,
            run_speed: 1.0,
            lang: String::new(),
        }
    }
}
#[derive(Debug, Clone)]

pub struct Model {
    pub settings: Settings,
    pub custom: Vec<Style>,
    pub dirty: bool,
    pub style_changed: bool,
    styles_path: PathBuf,
    settings_path: PathBuf,
}

impl Model {
    pub fn load() -> Self {
        let dir = store_folder();
        let styles_path = dir.join("styles.json");
        let settings_path = dir.join("settings.json");

        let mut settings = std::fs::read(&settings_path)
            .ok()
            .and_then(|d| serde_json::from_slice::<Settings>(&d).ok())
            .unwrap_or_default();
        if settings.lang.is_empty() {
            settings.lang = crate::i18n::detect().code().to_string();
        }
        settings.run_speed = settings.run_speed.clamp(0.5, 1.8);

        let mut custom = Vec::new();
        if let Ok(bytes) = std::fs::read(&styles_path) {
            match serde_json::from_slice::<Vec<Style>>(&bytes) {
                Ok(list) => custom = list,
                Err(_) => {
                    let ts = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    let _ = std::fs::copy(&styles_path, dir.join(format!("styles-unreadable-{ts}.json")));
                }
            }
        }

        Self {
            settings,
            custom,
            dirty: false,
            style_changed: false,
            styles_path,
            settings_path,
        }
    }

    pub fn current(&self) -> &Style {
        self.custom
            .iter()
            .find(|s| s.id == self.settings.selected)
            .or_else(|| Style::builtins().iter().find(|s| s.id == self.settings.selected))
            .unwrap_or(&Style::builtins()[0])
    }

    pub fn select(&mut self, id: &str) {
        if self.settings.selected != id {
            self.settings.selected = id.to_string();
            self.dirty = true;
            self.style_changed = true;
        }
    }

    pub fn edit<F: FnOnce(&mut Style)>(&mut self, f: F) {
        let old = self.current().clone();
        let mut s = old.clone();
        f(&mut s);
        if s == old {
            return;
        }
        if s.is_builtin() {
            s.id = new_id();
            if s.name == old.name {
                s.name = format!("My {}", old.name);
            }
            self.settings.selected = s.id.clone();
            self.custom.push(s);
        } else if let Some(slot) = self.custom.iter_mut().find(|x| x.id == s.id) {
            *slot = s;
        }
        self.dirty = true;
        self.style_changed = true;
    }

    pub fn add(&mut self, s: Style) {
        self.settings.selected = s.id.clone();
        self.custom.push(s);
        self.dirty = true;
        self.style_changed = true;
    }

    pub fn duplicate(&mut self) {
        let mut s = self.current().clone();
        s.id = new_id();
        s.name = format!("My {}", s.name.replace("My ", ""));
        self.add(s);
    }

    pub fn remove(&mut self, id: &str) {
        self.custom.retain(|s| s.id != id);
        if self.settings.selected == id {
            self.settings.selected = "midnight".to_string();
            self.style_changed = true;
        }
        self.dirty = true;
    }

    pub fn save(&mut self) {
        atomic_write_json(&self.styles_path, &self.custom);
        atomic_write_json(&self.settings_path, &self.settings);
        self.dirty = false;
    }
}

fn atomic_write_json<T: Serialize>(path: &PathBuf, value: &T) {
    let Ok(bytes) = serde_json::to_vec(value) else {
        return;
    };
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, &bytes).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}
