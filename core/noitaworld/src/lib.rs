//! NoitaWorld: seeded, colourful, living falling-sand pixel worlds for the Glowgrid world layer.
//!
//! One engine for every target: the web (`core/noitaworld.js` loads its wasm build), the PNG/soak/bench CLI
//! (`tools/noitaworld-cli`) and the native Wayland live wallpaper (`kit/desktop/noitaworld-wallpaper`).
//!
//! ```
//! let mut w = noitaworld::World::new(160, 90, noitaworld::seed("alchemy"), None, 40);
//! let frame: &[u32] = w.step(); // one simulation step, particles and a paint; pixels are ABGR (bytes R, G, B, A)
//! assert_eq!(frame.len(), 160 * 90);
//! ```
//!
//! Pipeline: 1 terrain (noise + cellular smoothing, or dunes / isles / vault / temple shapes), 2 depth-shaded
//! solids with ore veins and loose bits, 3 liquids poured, sources placed (springs over falls, sand pours, drips)
//! and all of it settled by the simulation, 4 props, 5 stepped three-ring light halos, 6 scrolling wall layer and
//! the lit palette, 7 the living world: one simulation step, particles and a paint per frame.
//!
//! Simulation: a falling-sand cellular automaton on the world grid. Powders fall, slide to their angle of repose
//! and sink through liquids; liquids fall, flow, level and order by density (tokens.json world.liquidPhysics);
//! lava turns water-like liquids to steam and itself to rubble, melts ice and snow, and lights what burns; fire
//! spreads through vines, fungus and oil, leaving ash and smoke; steam and smoke rise and fade (steam can fall
//! again as water). Sources (springs, pours, drips, vents, torches, snow, embers) keep a world alive, and every
//! material has a budget: past it, resting surfaces evaporate and sources pause, so a world never floods or
//! drains. Burnt growth regrows. Rows run bottom-up, alternating left/right each frame; only the 16x16 chunks
//! that changed last frame (plus a few stirred at random) are simulated. Same seed, same world, frame by frame.
//! The biome and liquid colours come from tokens.json "world" (generated into `tokens.rs`).

mod tokens;
mod world;

pub use tokens::{BIOMES, GLOWING, LIQUIDS, LIQUID_PHYSICS};
pub use world::World;

/// One biome from tokens.json `world.biomes`. Colours are 0xRRGGBB.
#[derive(Debug)]
pub struct Biome {
    pub key: &'static str,
    pub name: &'static str,
    /// cave, dunes, isles, vault or temple
    pub shape: &'static str,
    /// wall layers (caves: far, far lit, near) or sky bands + cloud + near hills (dunes, isles)
    pub wall: &'static [u32],
    /// terrain ramp, dark to lit edge
    pub ramp: [u32; 5],
    pub ore: u32,
    pub light: u32,
    pub liquid: &'static str,
    pub liquid2: Option<&'static str>,
    /// falls: l liquid, s sand, w wide
    pub falls: &'static str,
    pub sand: Option<[u32; 2]>,
    pub vine: Option<u32>,
    pub particles: &'static [&'static str],
    pub props: &'static [&'static str],
    pub density: f64,
    /// ore vein rate, 0.0 = default
    pub veins: f64,
    /// particle rate, 0.0 = default (1)
    pub particle_rate: f64,
    pub glints: bool,
    pub materials: &'static str,
}

/// The numeric seed a value hashes to: decimal or 0x-hex numbers as themselves (mod 2^32), any other text
/// FNV-1a hashed over its UTF-16 code units (the same numbers the old JS engine gave).
pub fn seed(s: &str) -> u32 {
    let s = s.trim();
    let hex = s.len() > 2 && s[..2].eq_ignore_ascii_case("0x") && s[2..].chars().all(|c| c.is_ascii_hexdigit());
    if hex {
        return s[2..].chars().fold(0u32, |a, c| a.wrapping_mul(16).wrapping_add(c.to_digit(16).unwrap_or(0)));
    }
    if !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) {
        return s.chars().fold(0u32, |a, c| a.wrapping_mul(10).wrapping_add(c.to_digit(10).unwrap_or(0)));
    }
    s.encode_utf16().fold(2166136261u32, |h, c| (h ^ c as u32).wrapping_mul(16777619))
}

/// The biome a seed (and optional key, name or index) picks.
pub fn pick_biome(seed: u32, biome: Option<&str>) -> usize {
    let mut r = Mulberry(seed);
    pick(biome, &mut r)
}

pub(crate) fn pick(biome: Option<&str>, r: &mut Mulberry) -> usize {
    let mut i = (r.next() * BIOMES.len() as f64) as usize;
    if let Some(o) = biome {
        for (j, b) in BIOMES.iter().enumerate() {
            if b.key == o || b.name == o || o.parse::<usize>() == Ok(j) {
                i = j;
            }
        }
    }
    i
}

/// Material names, indexed like `World::count` and `World::budget`.
pub fn materials() -> Vec<&'static str> {
    let mut v = vec![
        "air", "rock", "brick", "prop", "ice", "vine", "fungus", "sand", "snow", "ash", "rubble", "steam", "smoke", "fire",
    ];
    v.extend(LIQUID_PHYSICS.iter().map(|l| l.0));
    v
}

/// 0xRRGGBB -> opaque ABGR (memory order R, G, B, A, as a canvas ImageData or an RGBA PNG wants).
pub(crate) fn abgr(rgb: u32) -> u32 {
    0xff00_0000 | (rgb & 0xff) << 16 | (rgb & 0xff00) | (rgb >> 16 & 0xff)
}

/// Mix two ABGR colours by t (0 = a), opaque.
pub(crate) fn mix(a: u32, b: u32, t: f64) -> u32 {
    let ch = |s: u32| {
        let (x, y) = ((a >> s & 255) as f64, (b >> s & 255) as f64);
        ((x + (y - x) * t) as u32) << s
    };
    0xff00_0000 | ch(16) | ch(8) | ch(0)
}

/// mulberry32: the generator's seeded uniform [0, 1).
#[derive(Clone)]
pub(crate) struct Mulberry(pub u32);

impl Mulberry {
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let a = self.0;
        let mut t = (a ^ a >> 15).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ t >> 7).wrapping_mul(61 | t)) ^ t;
        (t ^ t >> 14) as f64 / 4294967296.0
    }
}

/// Smooth value noise, three octaves; `q` > 0 wraps x every q cells (a seamlessly scrolling layer).
pub(crate) struct Noise([f32; 4096]);

impl Noise {
    pub fn new(r: &mut Mulberry) -> Self {
        let mut p = [0f32; 4096];
        for v in p.iter_mut() {
            *v = r.next() as f32;
        }
        Noise(p)
    }
    fn v(&self, mut a: i32, b: i32, q: i32) -> f64 {
        if q != 0 {
            a = (a % q + q) % q;
        }
        self.0[(a.wrapping_mul(73856093) ^ b.wrapping_mul(19349663)) as usize & 4095] as f64
    }
    fn n(&self, x: f64, y: f64, s: f64, q: i32) -> f64 {
        let (fx, fy) = (x / s, y / s);
        let (ix, iy) = (fx.floor(), fy.floor());
        let (mut tx, mut ty) = (fx - ix, fy - iy);
        let (ix, iy) = (ix as i32, iy as i32);
        tx = tx * tx * (3.0 - 2.0 * tx);
        ty = ty * ty * (3.0 - 2.0 * ty);
        let (a, b, c, d) = (self.v(ix, iy, q), self.v(ix + 1, iy, q), self.v(ix, iy + 1, q), self.v(ix + 1, iy + 1, q));
        a + (b - a) * tx + (c - a + (a - b - c + d) * tx) * ty
    }
    pub fn at(&self, x: f64, y: f64, s: f64, q: i32) -> f64 {
        self.n(x, y, s, q) * 0.55 + self.n(x + 71.0, y + 13.0, s / 2.0, q * 2) * 0.3 + self.n(x + 5.0, y + 97.0, s / 4.0, q * 4) * 0.15
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_hash_like_the_js_engine() {
        assert_eq!(seed("42"), 42);
        assert_eq!(seed("0x10"), 16);
        assert_eq!(seed(""), 2166136261);
        assert_eq!(seed("a"), 0xe40c292c); // FNV-1a("a")
    }

    #[test]
    fn same_seed_same_frames() {
        let mut a = World::new(120, 80, seed("alchemy"), None, 10);
        let mut b = World::new(120, 80, seed("alchemy"), None, 10);
        for _ in 0..60 {
            assert_eq!(a.step(), b.step());
        }
    }

    #[test]
    fn every_biome_builds_and_moves() {
        for b in BIOMES {
            let mut w = World::new(160, 90, seed("test"), Some(b.key), 20);
            let first = w.buf().to_vec();
            for _ in 0..40 {
                w.step();
            }
            assert_ne!(first, w.buf(), "{} stood still", b.key);
        }
    }
}
