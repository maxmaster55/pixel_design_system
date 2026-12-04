//! wasm-bindgen face of the world engine, wrapped by core/noitaworld.js (which keeps the old make/draw/step API).
//! Pixels, counts and budgets are read straight out of wasm memory through the `*_ptr` exports.
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct World(noitaworld::World);

#[wasm_bindgen]
impl World {
    /// `biome`: key, name or index; empty = the seed picks. `warm`: steps before the first picture.
    #[wasm_bindgen(constructor)]
    pub fn new(w: u32, h: u32, seed: u32, biome: &str, warm: u32) -> World {
        let biome = (!biome.is_empty()).then_some(biome);
        World(noitaworld::World::new(w as usize, h as usize, seed, biome, warm))
    }
    /// One simulation step, particles and a paint.
    pub fn step(&mut self) {
        self.0.step();
    }
    pub fn buf_ptr(&self) -> *const u32 {
        self.0.buf().as_ptr()
    }
    pub fn count_ptr(&self) -> *const i32 {
        self.0.count().as_ptr()
    }
    pub fn budget_ptr(&self) -> *const f32 {
        self.0.budget().as_ptr()
    }
    pub fn biome_index(&self) -> u32 {
        self.0.biome_index as u32
    }
}

/// The numeric seed a text hashes to.
#[wasm_bindgen]
pub fn seed(s: &str) -> u32 {
    noitaworld::seed(s)
}

/// The biome index a seed (and optional key, name or index) picks.
#[wasm_bindgen]
pub fn pick_biome(seed: u32, biome: &str) -> u32 {
    noitaworld::pick_biome(seed, (!biome.is_empty()).then_some(biome)) as u32
}

/// Material names, comma separated (index = id in count/budget).
#[wasm_bindgen]
pub fn materials() -> String {
    noitaworld::materials().join(",")
}

/// The biome table as JSON: [{key, name, ramp, wall, ore, light, liquid, materials, props}] with rrggbb colours (no #, as before).
#[wasm_bindgen]
pub fn biomes() -> String {
    let hex = |c: &u32| format!("\"{c:06x}\"");
    let list = |v: &[String]| format!("[{}]", v.join(","));
    let q = |s: &str| format!("{s:?}");
    let rows: Vec<String> = noitaworld::BIOMES
        .iter()
        .map(|b| {
            format!(
                "{{\"key\":{},\"name\":{},\"ramp\":{},\"wall\":{},\"ore\":{},\"light\":{},\"liquid\":{},\"materials\":{},\"props\":{}}}",
                q(b.key), q(b.name), list(&b.ramp.iter().map(hex).collect::<Vec<_>>()), list(&b.wall.iter().map(hex).collect::<Vec<_>>()),
                hex(&b.ore), hex(&b.light), q(b.liquid), q(b.materials), q(&b.props.join(","))
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}
