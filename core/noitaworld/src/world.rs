//! The world: generation (`World::new`) and the living part (`World::step`: simulation, particles, paint).
use crate::{abgr, mix, pick, Biome, Mulberry, Noise, BIOMES, GLOWING, LIQUIDS, LIQUID_PHYSICS};
use std::collections::HashMap;

/// Width of the scrolling far-wall layer (it repeats every P cells).
const P: usize = 128;

// materials. kind: 0 air, 1 still (terrain, props, ice, growth), 2 powder, 3 liquid, 4 gas, 5 fire.
// Liquids follow tokens.json world.liquidPhysics from L0 on.
const ROCK: u8 = 1;
const PROP: u8 = 3;
const ICE: u8 = 4;
const VIN: u8 = 5;
const FUN: u8 = 6;
const SND: u8 = 7;
const SNW: u8 = 8;
const ASH: u8 = 9;
const RUB: u8 = 10;
const STM: u8 = 11;
const SMK: u8 = 12;
const FIR: u8 = 13;
const L0: u8 = 14;
const NM: usize = L0 as usize + LIQUID_PHYSICS.len();
const KD0: [u8; 14] = [0, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 5];
const DN0: [i8; 14] = [0, 127, 127, 127, 10, 127, 127, 30, 20, 22, 40, -1, -1, 127];
const STILL: u8 = 1;
const POWDER: u8 = 2;
const LIQUID: u8 = 3;
const GAS: u8 = 4;
const FIRE: u8 = 5;
/// powder colours (sand comes from the biome): snow, ash, steam, smoke
const MC: [(u8, &[u32]); 4] = [
    (SNW, &[0xffffff, 0xeaf6ff, 0xd8f0ff]),
    (ASH, &[0xa09090, 0x8a7a7a, 0x6a5a5a]),
    (STM, &[0xd8e8f0, 0xf4f8fa]),
    (SMK, &[0x4a3c3c, 0x5e4a46]),
];
const FC: [u32; 4] = [0xfff0a0, 0xffd040, 0xff9020, 0xff6a10];
const AM: [f64; 4] = [0.0, 0.12, 0.24, 0.38];
const FF: [f64; 3] = [0.0, 0.6, 1.0];
const FAR: u16 = u16::MAX;

/// A prop sprite: rows of palette letters ('.' = empty), anchored to a floor or a ceiling.
struct Sprite {
    name: &'static str,
    ceil: bool,
    rows: &'static [&'static str],
    /// light radius (0 = none)
    r: i32,
    /// ore-coloured light
    ore: bool,
    /// blinks
    blink: bool,
    /// grows: burns and regrows
    grows: bool,
}
const fn sp(name: &'static str, ceil: bool, rows: &'static [&'static str], r: i32) -> Sprite {
    Sprite { name, ceil, rows, r, ore: false, blink: false, grows: false }
}
const SPRITES: &[Sprite] = &[
    sp("torch", false, &[".F.", "FFF", ".F.", ".w.", ".w.", ".W."], 10),
    sp("candle", false, &["F", "Y", "b", "b", "B"], 6),
    sp("crystal", false, &["...c...", "..cC..c", "..cCDcC", ".ccCDCD", ".cCCDCD", "cCCCDDD"], 9),
    Sprite { ore: true, ..sp("crystal2", false, &["..e..", ".eE..", ".eEH.", "eEEHe", "eEEHH", "EEEHH", "EEHHH"], 9) },
    Sprite { grows: true, ..sp("mush", false, &[".cCCc.", "CCcCCC", "CCCCcC", "..ss..", "..ss..", "..ss.."], 7) },
    Sprite { grows: true, ..sp("mush2", false, &[".CC.", "CcCC", ".s..", ".s.."], 4) },
    sp("chest", false, &[".yyyy.", "yYYYYy", "yyYyyy", "yYkYYy", "yyyyyy"], 0),
    sp("potion", false, &[".k.", ".g.", "gPg", "PPP", "gPg"], 5),
    sp("skull", false, &[".bbb.", "bkbkb", ".bBb.", "bBbBb"], 0),
    Sprite { grows: true, ..sp("cactus", false, &[".G..", ".G.G", "GGGG", ".G..", ".G.."], 0) },
    Sprite { grows: true, ..sp("flower", false, &[".O.", "OYO", ".G.", ".G."], 0) },
    sp("icicle", true, &["III", "IiI", ".I.", ".I.", ".i."], 0),
    Sprite { blink: true, ..sp("lamp", true, &["k", "L"], 5) },
    sp("banner", true, &["YYY", "XXX", "XYX", "XXX", "X.X"], 0),
];
/// fixed sprite colours
fn fx(q: u8) -> u32 {
    match q {
        b'w' => 0x6a4020, b'W' => 0x8a5a30, b'b' => 0xe8e0c8, b'B' => 0xa89c80, b'k' => 0x1a1418, b'g' => 0xb8c0d0,
        b'Y' => 0xe8b83c, b'y' => 0x9a6a1a, b'I' => 0xbfeaff, b'i' => 0xffffff, b'G' => 0x3aa030, b's' => 0xe8d8e8,
        b'F' => 0xffb030, _ => 0xd02838, // X
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Spawn {
    /// near lights
    Light,
    /// over liquid surfaces
    Surface,
    Anywhere,
    /// the top third
    Top,
    /// in liquid
    InLiquid,
}
/// An ambient particle kind: colours (empty = the spawn cell's liquid), velocity, jitter, gravity, life, spawn.
struct Kind {
    name: &'static str,
    colors: &'static [u32],
    vx: f64,
    vy: f64,
    j: f64,
    g: f64,
    life: f64,
    spawn: Spawn,
    blinks: bool,
}
const fn kind(name: &'static str, colors: &'static [u32], vx: f64, vy: f64, j: f64, life: f64, spawn: Spawn) -> Kind {
    Kind { name, colors, vx, vy, j, g: 0.0, life, spawn, blinks: false }
}
const KINDS: &[Kind] = &[
    kind("ember", &[0xfff0a0, 0xffb030, 0xff6018], 0.0, -0.45, 0.35, 34.0, Spawn::Light),
    kind("smoke", &[0x4a3c3c, 0x5e4a46, 0x3a2e30], 0.0, -0.22, 0.2, 60.0, Spawn::Surface),
    kind("snow", &[0xffffff, 0xd8f0ff, 0xa8d8ff], 0.0, 0.32, 0.3, 300.0, Spawn::Top),
    kind("spore", &[0xffa0f0, 0xe060ff, 0x80fff0], 0.0, -0.12, 0.25, 120.0, Spawn::Light),
    Kind { blinks: true, ..kind("fly", &[0xf4ff78, 0xc8ff30], 0.0, 0.0, 0.5, 150.0, Spawn::Anywhere) },
    kind("petal", &[0xffb0d8, 0xfff0f8, 0xff7ab0], 0.15, 0.22, 0.25, 300.0, Spawn::Top),
    kind("bubble", &[], 0.0, -0.3, 0.15, 60.0, Spawn::InLiquid),
    Kind { blinks: true, ..kind("spark", &[0xffffff, 0xff9af8, 0xa0f8ff], 0.0, 0.0, 0.0, 10.0, Spawn::Light) },
    kind("mote", &[0xfff4b0, 0xffd860], 0.0, -0.12, 0.2, 140.0, Spawn::Anywhere),
    kind("ash", &[0xa09090, 0x6a5a5a, 0xff5030], 0.05, 0.18, 0.25, 200.0, Spawn::Top),
    kind("dust", &[0xc0aa88, 0x8a7a60], 0.08, 0.02, 0.15, 150.0, Spawn::Anywhere),
    Kind { g: 0.14, ..kind("splash", &[], 0.0, -0.7, 0.3, 12.0, Spawn::Anywhere) },
];
const K_EMBER: usize = 0;
const K_SNOW: usize = 2;
const K_PETAL: usize = 5;
const K_BUBBLE: usize = 6;
const K_ASH: usize = 9;
const K_SPLASH: usize = 11;

struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    j: f64,
    g: f64,
    life: f64,
    /// ABGR, 0 = none
    c: u32,
    kind: usize,
    id: i32,
    dead: bool,
}

/// A source: every step each of its `w` cells from `i` becomes material `t` with chance `p` while it has room.
struct Source {
    i: usize,
    w: usize,
    t: u8,
    p: f64,
}

struct Light {
    x: i32,
    y: i32,
    r: i32,
    c: u32,
    hot: bool,
}

/// A living world: `buf` holds the current picture, `step()` advances it one frame.
pub struct World {
    pub w: usize,
    pub h: usize,
    pub seed: u32,
    pub biome_index: usize,
    biome: &'static Biome,
    gw: i32,
    gh: i32,
    n: usize,
    open: bool,
    dunes: bool,
    // per material: kind, density, flow, burn frames, slide chance, gas life; shades (palette indices)
    kd: [u8; NM],
    dn: [i8; NM],
    fw: [u8; NM],
    bt: [u8; NM],
    rp: [f32; NM],
    lf0: [u8; NM],
    ms: Vec<Vec<u16>>,
    li: [u16; NM],
    lqc: [u32; NM],
    wat: u8,
    lav: u8,
    oil: u8,
    // the grid: material, shade, life, fall speed, last tick moved
    m: Vec<u8>,
    sh: Vec<u16>,
    lf: Vec<u8>,
    vy: Vec<u8>,
    tk: Vec<u8>,
    cnt: [i32; NM],
    bud: [f32; NM],
    dec: [f32; NM],
    // 16x16 chunk wake flags: aw = this step's, nx = next step's (what changed)
    cw: usize,
    chh: usize,
    aw: Vec<u8>,
    nx: Vec<u8>,
    tick: u8,
    rs: u32,
    ra: Mulberry,
    sources: Vec<Source>,
    loose: Vec<usize>,
    grow: Vec<(usize, u8, u16)>,
    flick: Vec<usize>,
    blink: Vec<(usize, u32)>,
    glint: Vec<usize>,
    surf: Vec<usize>,
    liq: Vec<usize>,
    lights: Vec<Light>,
    ps: Vec<Particle>,
    pm: usize,
    xs: Vec<usize>,
    fr: i32,
    // paint: palette, light level/colour per cell, flicker, wall layer, lit lookup
    pco: Vec<u32>,
    pfa: Vec<u8>,
    pmap: HashMap<u64, u16>,
    fp: u16,
    lv: Vec<u8>,
    lk: Vec<u8>,
    lh: Vec<u8>,
    nl: usize,
    fo: Vec<u8>,
    fa: Vec<u8>,
    bg: Vec<u16>,
    pw: [u16; 4],
    lut: Vec<u32>,
    ox: i32,
    olay: Vec<usize>,
    sf: Vec<u8>,
    hl: Vec<u8>,
    fc: [u32; 4],
    buf: Vec<u32>,
}

/// The material id of a liquid by name (ice is its own still material).
fn liquid_id(name: &str) -> u8 {
    if name == "ice" { ICE } else { L0 + LIQUID_PHYSICS.iter().position(|l| l.0 == name).unwrap_or(0) as u8 }
}

/// R(a, c): a whole number in [floor a, floor c] from the generator.
fn rr(r: &mut Mulberry, a: f64, c: f64) -> i32 {
    let a = a.floor();
    (a + (r.next() * (c.floor() - a + 1.0)).floor()) as i32
}

impl World {
    /// Make a world of `w` x `h` cells from `seed`; `biome` = key, name or index (None: the seed picks);
    /// `warm` = steps simulated before the first picture (40 is the usual).
    pub fn new(w: usize, h: usize, seed: u32, biome: Option<&str>, warm: u32) -> World {
        let mut r = Mulberry(seed);
        let bi = pick(biome, &mut r);
        let b = &BIOMES[bi];
        let ra = Mulberry(seed ^ 0x9e37_79b9);
        let nz = Noise::new(&mut r);
        let (gw, gh, n) = (w as i32, h as i32, w * h);
        let sky = b.shape == "dunes" || b.shape == "isles";
        let (cw, chh) = ((w + 15) >> 4, (h + 15) >> 4);
        let mut kd = [0u8; NM];
        let mut dn = [0i8; NM];
        let mut fw = [0u8; NM];
        kd[..14].copy_from_slice(&KD0);
        dn[..14].copy_from_slice(&DN0);
        fw[ICE as usize] = 3;
        for (j, l) in LIQUID_PHYSICS.iter().enumerate() {
            kd[L0 as usize + j] = LIQUID;
            dn[L0 as usize + j] = l.1;
            fw[L0 as usize + j] = l.2;
        }
        let (wat, lav, oil) = (liquid_id("water"), liquid_id("lava"), liquid_id("oil"));
        let mut bt = [0u8; NM];
        let mut rp = [0f32; NM];
        let mut lf0 = [0u8; NM];
        bt[VIN as usize] = 40;
        bt[FUN as usize] = 70;
        bt[oil as usize] = 24;
        rp[SND as usize] = 0.9;
        rp[SNW as usize] = 0.3;
        rp[ASH as usize] = 0.6;
        rp[RUB as usize] = 0.45;
        lf0[STM as usize] = 90;
        lf0[SMK as usize] = 50;
        let tcol: Vec<u32> = b.ramp.iter().map(|&c| abgr(c)).collect();
        let pm = 10.max((n as f64 / 380.0 * if b.particle_rate != 0.0 { b.particle_rate } else { 1.0 }).floor() as usize);
        let xs = b.particles.iter().filter_map(|p| KINDS.iter().position(|k| k.name == *p)).collect();
        let mut wd = World {
            w, h, seed, biome_index: bi, biome: b, gw, gh, n, open: b.shape == "isles", dunes: b.shape == "dunes",
            kd, dn, fw, bt, rp, lf0, ms: vec![Vec::new(); NM], li: [0; NM], lqc: [0; NM], wat, lav, oil,
            m: vec![0; n], sh: vec![0; n], lf: vec![0; n], vy: vec![0; n], tk: vec![0; n],
            cnt: [0; NM], bud: [0.0; NM], dec: [0.0; NM],
            cw, chh, aw: vec![0; cw * chh], nx: vec![1; cw * chh], tick: 0, rs: match (seed ^ 0x5bd1_e995) as i32 { 0 => 1, v => v as u32 },
            ra, sources: Vec::new(), loose: Vec::new(), grow: Vec::new(), flick: Vec::new(), blink: Vec::new(),
            glint: Vec::new(), surf: Vec::new(), liq: Vec::new(), lights: Vec::new(), ps: Vec::new(), pm, xs, fr: 0,
            pco: Vec::new(), pfa: Vec::new(), pmap: HashMap::new(), fp: 0, lv: vec![0; n], lk: vec![0; n], lh: Vec::new(),
            nl: 1, fo: Vec::new(), fa: vec![0; P * h], bg: vec![0; n], pw: [0; 4], lut: Vec::new(), ox: -1,
            olay: Vec::new(), sf: vec![0; cw * chh], hl: vec![0; cw * chh], fc: FC.map(abgr), buf: vec![0; n],
        };
        // palette: every colour a cell can show, with how strongly light tints it (0 none, 1 solids and liquids, 2 background)
        let sand = b.sand.unwrap_or([b.ramp[4], b.ramp[3]]);
        for t in SND..NM as u8 {
            let cols: Option<&[u32]> = if t == SND { Some(&sand) } else { MC.iter().find(|m| m.0 == t).map(|m| m.1) };
            if let Some(cols) = cols {
                let shades: Vec<u16> = cols.iter().map(|&c| wd.pal(abgr(c), 1, false)).collect();
                wd.ms[t as usize] = shades;
            }
        }
        let bk = abgr(0);
        let rubble = vec![wd.pal(mix(tcol[1], bk, 0.25), 1, false), wd.pal(tcol[0], 1, false)];
        wd.ms[RUB as usize] = rubble;
        wd.fp = wd.pal(wd.fc[0], 0, true);
        for k in 1..4 {
            wd.pal(wd.fc[k], 0, true);
        }
        for name in LIQUID_PHYSICS.iter().map(|l| l.0).chain(std::iter::once("ice")) {
            let q = LIQUIDS.iter().find(|l| l.0 == name).map(|l| l.1.map(abgr)).unwrap_or([bk; 3]);
            let t = liquid_id(name) as usize;
            wd.li[t] = wd.pal(q[0], 1, true);
            wd.pal(q[1], 1, true);
            wd.pal(q[2], 1, true);
            wd.lqc[t] = q[2];
        }
        wd.generate(&mut r, &nz, sky, &tcol);
        for _ in 0..warm {
            wd.sim();
            wd.parts();
        }
        wd.paint();
        wd
    }

    pub fn biome(&self) -> &'static Biome {
        self.biome
    }
    /// The current picture, `w * h` ABGR pixels.
    pub fn buf(&self) -> &[u32] {
        &self.buf
    }
    /// Cells per material (see `materials()`).
    pub fn count(&self) -> &[i32] {
        &self.cnt
    }
    /// Each material's budget: past it surfaces evaporate and sources pause.
    pub fn budget(&self) -> &[f32] {
        &self.bud
    }
    /// Advance the simulation one frame and return the picture.
    pub fn step(&mut self) -> &[u32] {
        self.sim();
        self.parts();
        self.paint();
        &self.buf
    }

    fn pal(&mut self, c: u32, f: u8, fresh: bool) -> u16 {
        let key = c as u64 * 4 + f as u64;
        if !fresh {
            if let Some(&v) = self.pmap.get(&key) {
                return v;
            }
        }
        let v = self.pco.len() as u16;
        self.pco.push(c);
        self.pfa.push(f);
        if !fresh {
            self.pmap.insert(key, v);
        }
        v
    }

    fn at(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.gw || y >= self.gh { 1 } else { self.m[(y * self.gw + x) as usize] }
    }

    fn generate(&mut self, r: &mut Mulberry, nz: &Noise, sky: bool, tcol: &[u32]) {
        let b = self.biome;
        let (gw, gh, n) = (self.gw, self.gh, self.n);
        let gwu = gw as usize;
        let sz = 9f64.max(40f64.min(gh as f64 / 4.0));
        let (o, l) = (abgr(b.ore), abgr(b.light));
        let (wh, bk) = (abgr(0xffffff), abgr(0));
        let mut col = vec![0u32; n];
        let mut lights: Vec<Light> = Vec::new();
        // 1 terrain
        if sky {
            let ph = r.next() * 6.0;
            for x in 0..gw {
                let (xf, ghf) = (x as f64, gh as f64);
                let hg = if self.dunes { ghf * 0.55 + (xf * 0.05 + ph).sin() * ghf * 0.07 + (nz.at(xf, 0.0, 24.0, 0) - 0.5) * ghf * 0.2 } else { ghf + 9.0 };
                for y in 0..gh {
                    let yf = y as f64;
                    self.m[(y * gw + x) as usize] = (yf > hg && !(yf > hg + 5.0 && nz.at(xf, yf, sz * 0.7, 0) > 0.62)) as u8;
                }
            }
            if self.open {
                for _ in 0..2 + gw / 55 {
                    let cx = rr(r, 0.0, gw as f64);
                    let cy = rr(r, gh as f64 * 0.22, gh as f64 * 0.82);
                    let hw = rr(r, 7.0, 9f64.max(gw as f64 / 7.0));
                    for x in cx - hw..=cx + hw {
                        let tt = (x - cx) as f64 / hw as f64;
                        let tp = cy - (nz.at(x as f64, cy as f64, 6.0, 0) * 3.0).floor() as i32;
                        let bt = cy + ((1.0 - tt * tt) * hw as f64 * 0.6 * (0.5 + nz.at(x as f64, cy as f64 * 2.0, 4.0, 0) * 0.7)).floor() as i32;
                        for y in tp..=bt {
                            if x >= 0 && x < gw && y >= 0 && y < gh {
                                self.m[(y * gw + x) as usize] = 1;
                            }
                        }
                    }
                }
            } else {
                let px = rr(r, gw as f64 * 0.2, gw as f64 * 0.8);
                let mut py = 0;
                while py < gh - 1 && self.m[(py * gw + px) as usize] == 0 {
                    py += 1;
                }
                let ph = rr(r, 8.0, gh as f64 * 0.28);
                for j in 0..ph {
                    for x in px - ph + j..=px + ph - j {
                        if x >= 0 && x < gw && py - j > 0 {
                            self.m[((py - j) * gw + x) as usize] = 2;
                        }
                    }
                }
            }
        } else {
            for y in 0..gh {
                for x in 0..gw {
                    let e = y.min(gh - 1 - y) as f64 / gh as f64;
                    let v = nz.at(x as f64, y as f64, sz, 0) + if e < 0.14 { (0.14 - e) * 3.0 } else { 0.0 };
                    self.m[(y * gw + x) as usize] = (v > b.density) as u8;
                }
            }
            for _ in 0..2 {
                let mut m2 = self.m.clone();
                for y in 0..gh {
                    for x in 0..gw {
                        let mut c = 0;
                        for j in -1..2 {
                            for q in -1..2 {
                                if (j | q) != 0 && self.at(x + q, y + j) != 0 {
                                    c += 1;
                                }
                            }
                        }
                        let i = (y * gw + x) as usize;
                        m2[i] = if c > 4 { 1 } else if c < 4 { 0 } else { self.m[i] };
                    }
                }
                self.m = m2;
            }
            if b.shape != "cave" {
                for _ in 0..2 + n / 7000 {
                    let (rw, rh) = (rr(r, 12.0, 30.0), rr(r, 8.0, 14.0));
                    let (rx, ry) = (rr(r, 0.0, (gw - rw) as f64), rr(r, 2.0, (gh - rh - 2) as f64));
                    for y in ry.max(0)..(ry + rh).min(gh) {
                        for x in rx.max(0)..(rx + rw).min(gw) {
                            let i = (y * gw + x) as usize;
                            let edge = y < ry + 2 || y >= ry + rh - 2 || x < rx + 2 || x >= rx + rw - 2;
                            self.m[i] = if edge && (self.m[i] != 0 || y >= ry + rh - 2 || y < ry + 2) { 2 } else { 0 };
                        }
                    }
                }
            }
        }
        // 2 depth + colour of solids; loose bits (rock hanging by two neighbours or fewer) will fall one day as rubble
        let mut dp: Vec<u8> = self.m.iter().map(|&v| if v != 0 { 9 } else { 0 }).collect();
        for k in 1u8..6 {
            for y in 0..gh {
                for x in 0..gw {
                    let i = (y * gw + x) as usize;
                    if dp[i] != 9 {
                        continue;
                    }
                    let km = k.wrapping_sub(1);
                    let near = |j: Option<usize>| j.is_some_and(|j| j < n && dp[j] == km);
                    let exposed = self.at(x - 1, y) == 0 || self.at(x + 1, y) == 0 || self.at(x, y - 1) == 0 || self.at(x, y + 1) == 0;
                    if exposed
                        || (k > 1
                            && (near(i.checked_sub(1))
                                || near(Some(i + 1))
                                || (y > 0 && near(Some(i - gwu)))
                                || (y < gh - 1 && near(Some(i + gwu)))))
                    {
                        dp[i] = k;
                    }
                }
            }
        }
        let t = tcol;
        for y in 0..gh {
            for x in 0..gw {
                let i = (y * gw + x) as usize;
                let d = dp[i];
                if d == 0 {
                    continue;
                }
                if self.m[i] == 2 {
                    let br = if b.shape == "vault" { x % 8 == 0 || y % 5 == 0 } else { y % 3 == 2 || (x + (y / 3 % 2) * 3) % 6 == 0 };
                    col[i] = if br { t[1] } else if b.shape == "vault" && x % 8 == 1 && y % 5 == 1 { o } else if self.at(x, y - 1) == 0 { t[4] } else { t[3] };
                    if br && b.shape == "temple" && y % 9 == 2 {
                        col[i] = o;
                    }
                    continue;
                }
                let tx = nz.at(x as f64 * 2.0, y as f64 * 3.0, 6.0, 0);
                let dz = (x + y) & 1 != 0;
                let ix = match d {
                    1 => if self.at(x, y - 1) == 0 { 4 } else { 3 },
                    2 => if tx > 0.45 || dz { 3 } else { 2 },
                    _ => 1 + (tx > 0.58 || (tx > 0.54 && dz)) as usize - (tx < 0.36 || (tx < 0.4 && dz)) as usize,
                };
                col[i] = t[ix];
                if d == 2 && self.at(x, y - 2) == 0 && self.at(x, y - 3) == 0 && b.vine.is_some() && r.next() < 0.3 {
                    col[i] = t[4];
                }
                let ov = nz.at(x as f64 + 300.0, y as f64, 7.0, 0);
                if d > 1 && (ov - 0.5).abs() < if b.veins != 0.0 { b.veins } else { 0.022 } {
                    col[i] = mix(o, bk, if (x + y) & 1 != 0 { 0.0 } else { 0.3 });
                    if d < 4 && self.glint.len() < 300 {
                        self.glint.push(i);
                    }
                }
                if d == 1 && y < gh - 1 && self.m[i + gwu] == 0 {
                    let mut nb = 0;
                    for j in -1..2 {
                        for q in -1..2 {
                            if (j | q) != 0 && self.at(x + q, y + j) != 0 {
                                nb += 1;
                            }
                        }
                    }
                    if nb < 3 {
                        self.loose.push(i);
                    }
                }
            }
        }
        for i in 0..n {
            if self.m[i] != 0 {
                self.sh[i] = self.pal(col[i], 1, false);
            }
        }
        if self.dunes {
            // loose dune skin
            for x in 0..gw {
                let mut y = 0;
                while y < gh && self.m[(y * gw + x) as usize] == 0 {
                    y += 1;
                }
                for k in 0..3 {
                    if y + k < gh && self.m[((y + k) * gw + x) as usize] == ROCK {
                        self.m[((y + k) * gw + x) as usize] = SND;
                    }
                }
            }
        }
        // 3 liquids poured, sources placed, then the simulation settles everything
        let lid = liquid_id;
        let hot = |name: &str| GLOWING.contains(&name);
        let lq1 = |name: &str| LIQUIDS.iter().find(|l| l.0 == name).map(|l| abgr(l.1[1])).unwrap_or(bk);
        let mut qn_list: Vec<u8> = Vec::new();
        let pour = |wd: &mut World, qn_list: &mut Vec<u8>, x: i32, mut y: i32, qn: &str, amt: i32| {
            let t = lid(qn);
            if !qn_list.contains(&t) {
                qn_list.push(t);
            }
            while y < gh - 1 && wd.m[((y + 1) * gw + x) as usize] == 0 {
                y += 1;
            }
            for c in 0..amt {
                let (x0, y0) = (x + c % 7 - 3, y - c / 7);
                if x0 < 0 || x0 >= gw || y0 < 0 {
                    break;
                }
                let ii = (y0 * gw + x0) as usize;
                if wd.m[ii] == 0 {
                    wd.m[ii] = t;
                }
            }
        };
        let ceil = |wd: &World, r: &mut Mulberry, w: i32, min: i32| -> Option<(i32, i32, i32)> {
            for _ in 0..40 {
                let x = rr(r, 2.0, (gw - 2 - w) as f64);
                let mut y = rr(r, 1.0, (gh - 2) as f64);
                if wd.at(x, y) != 0 {
                    continue;
                }
                while y > 0 && wd.at(x, y - 1) == 0 {
                    y -= 1;
                }
                if y == 0 || (sky && y < 3) {
                    continue;
                }
                let mut y1 = y;
                while y1 < gh && wd.at(x, y1) == 0 && wd.at(x + w - 1, y1) == 0 {
                    y1 += 1;
                }
                if y1 - y >= min {
                    return Some((x, y, y1));
                }
            }
            None
        };
        let mut sand_room = 0.0;
        let wide = b.falls.contains('w');
        let falls = if b.falls.is_empty() { 0 } else { rr(r, 1.0, 3.0) };
        for _ in 0..falls {
            let sand = b.falls.contains('s') && (!b.falls.contains('l') || r.next() < 0.5);
            let w = if sand { rr(r, 2.0, 3.0) } else if wide { rr(r, 3.0, 5.0) } else { rr(r, 2.0, 3.0) };
            let Some((sx, sy, sy1)) = ceil(self, r, w, if sand { 20 } else { 10 }) else { continue };
            if sand {
                self.sources.push(Source { i: (sy * gw + sx) as usize, w: w as usize, t: SND, p: 0.8 });
                sand_room += 0.4 * ((sy1 - sy) * (sy1 - sy)) as f64;
                continue;
            }
            let qn = if b.liquid == "ice" { "water" } else { b.liquid };
            self.sources.push(Source { i: (sy * gw + sx) as usize, w: w as usize, t: lid(qn), p: 1.0 });
            if sy1 < gh {
                let amt = rr(r, 40.0, 90.0);
                pour(self, &mut qn_list, sx, sy1 - 1, qn, amt);
            }
            if hot(qn) {
                let mut j = sy;
                while j < sy1 {
                    lights.push(Light { x: sx, y: j, r: 6, c: lq1(qn), hot: true });
                    j += 8;
                }
            }
        }
        for _ in 0..2 + n / 4000 {
            let x = rr(r, 4.0, (gw - 5) as f64);
            let y = rr(r, 1.0, (gh - 2) as f64);
            if self.at(x, y) == 0 {
                let qn = match b.liquid2 {
                    Some(q2) if r.next() < 0.3 => q2,
                    _ => b.liquid,
                };
                let amt = rr(r, 20.0, 70.0);
                pour(self, &mut qn_list, x, y, qn, amt);
            }
        }
        // drips
        let mut k = 3 + n / 9000;
        while !qn_list.is_empty() && k > 0 {
            k -= 1;
            if let Some((sx, sy, _)) = ceil(self, r, 1, 6) {
                let t = qn_list[k % qn_list.len()];
                self.sources.push(Source { i: (sy * gw + sx) as usize, w: 1, t: if t == ICE { self.wat } else { t }, p: 1.0 / 45.0 });
            }
        }
        for i in 0..n {
            self.cnt[self.m[i] as usize] += 1;
        }
        for t in 0..NM {
            self.bud[t] = (self.cnt[t] as f64 * 1.2 + n as f64 / 300.0) as f32;
        }
        self.bud[SND as usize] = (self.cnt[SND as usize] as f64 + (n as f64 / 60.0).min(sand_room)) as f32;
        self.bud[FIR as usize] = (n as f64 / 150.0) as f32;
        self.kd[ICE as usize] = LIQUID;
        for _ in 0..150 {
            self.sim();
        }
        self.kd[ICE as usize] = STILL;
        // 4 props
        let mut pc = vec![0u32; n];
        let mut pp = vec![0u8; n];
        let po = [0x86e03a, 0x4a9cff, 0xff7a22, 0xc070ff].map(abgr);
        let vc = abgr(b.vine.unwrap_or(0x3aa030));
        let tg = 12.max(n / 600);
        let mut placed = 0;
        let mut tries = tg * 12;
        while tries > 0 && placed < tg {
            tries -= 1;
            let nm = b.props[(r.next() * b.props.len() as f64) as usize];
            let spr = SPRITES.iter().find(|s| s.name == nm);
            let x = rr(r, 1.0, (gw - 2) as f64);
            let mut y = rr(r, 1.0, (gh - 2) as f64);
            if self.at(x, y) != 0 || (spr.is_none() && !(nm.contains("pipe") || nm.contains("vine") || nm.contains("ruin"))) {
                continue;
            }
            let idx = |x: i32, y: i32| (y * gw + x) as usize;
            let up = spr.map_or(nm == "vine", |s| s.ceil);
            if nm == "pipe" {
                // pipes drip
                let mut x1 = x;
                while x1 < gw - 1 && self.m[idx(x1, y)] == 0 && self.m[idx(x1, y + 1)] == 0 {
                    x1 += 1;
                }
                if x1 - x < 10 {
                    continue;
                }
                for j in x..x1 {
                    pc[idx(j, y)] = if j % 8 == 0 { o } else { t[4] };
                    pp[idx(j, y)] = PROP;
                    pc[idx(j, y + 1)] = if j % 8 == 0 { o } else { t[2] };
                    pp[idx(j, y + 1)] = PROP;
                }
                if y < gh - 3 && self.m[idx(x1 - 1, y + 2)] == 0 {
                    self.sources.push(Source { i: idx(x1 - 1, y + 2), w: 1, t: self.wat, p: 1.0 / 30.0 });
                }
                placed += 1;
                continue;
            }
            if up {
                while y > 0 && self.m[idx(x, y - 1)] == 0 {
                    y -= 1;
                }
            } else {
                while y < gh - 1 && self.m[idx(x, y + 1)] == 0 {
                    y += 1;
                }
            }
            if y <= 0 || y >= gh - 1 || self.kd[self.m[idx(x, if up { y - 1 } else { y + 1 })] as usize] > POWDER {
                continue;
            }
            macro_rules! put {
                ($ii:expr, $c:expr, $k:expr) => {{
                    let (ii, c, k) = ($ii, $c, $k);
                    pc[ii] = c;
                    pp[ii] = k;
                }};
            }
            if nm == "vine" {
                let vl = rr(r, 4.0, 16.0);
                let mut j = 0;
                while j < vl && y + j < gh && self.m[idx(x, y + j)] == 0 && pp[idx(x, y + j)] == 0 {
                    put!(idx(x, y + j), vc, VIN);
                    let sx = x + if j & 2 != 0 { 1 } else { -1 };
                    if j % 3 == 1 && sx >= 0 && sx < gw && self.m[idx(sx, y + j)] == 0 {
                        put!(idx(sx, y + j), mix(vc, wh, 0.3), VIN);
                    }
                    j += 1;
                }
                if r.next() < 0.3 && j > 2 {
                    put!(idx(x, y + j - 1), o, PROP);
                    lights.push(Light { x, y: y + j - 1, r: 5, c: o, hot: false });
                }
                placed += 1;
                continue;
            }
            if nm == "ruin" {
                let (rw, rh) = (rr(r, 6.0, 14.0), rr(r, 4.0, 9.0));
                for j in 0..rw {
                    let rc = rh - rr(r, 0.0, 3.0);
                    for a in 0..rc {
                        let (x0, y0) = (x - (rw >> 1) + j, y - a);
                        if x0 < 0 || x0 >= gw || y0 < 0 || self.m[idx(x0, y0)] != 0 || pp[idx(x0, y0)] != 0 {
                            continue;
                        }
                        let mo = a % 3 == 2 || (x0 + (a / 3 % 2) * 3) % 6 == 0;
                        let top = a == rc - 1 && b.vine.is_some();
                        put!(idx(x0, y0), if top { vc } else if mo { t[1] } else { mix(t[3], wh, 0.18) }, if top { VIN } else { PROP });
                    }
                }
                placed += 1;
                continue;
            }
            let s = spr.expect("sprite");
            let (hh, ww) = (s.rows.len() as i32, s.rows[0].len() as i32);
            let (x0, y0) = (x - (ww >> 1), if up { y } else { y - hh + 1 });
            let fits = s.rows.iter().enumerate().all(|(a, row)| {
                row.bytes().enumerate().all(|(c, q)| {
                    let (xx, yy) = (x0 + c as i32, y0 + a as i32);
                    q == b'.' || (xx >= 0 && yy >= 0 && xx < gw && yy < gh && self.m[idx(xx, yy)] == 0 && pp[idx(xx, yy)] == 0)
                })
            });
            if !fits {
                continue;
            }
            let pv = po[(r.next() * 4.0) as usize];
            let lc = if s.ore { o } else if nm == "potion" { pv } else { l };
            let cm = |q: u8| -> u32 {
                match q {
                    b'C' => l, b'c' => mix(l, wh, 0.5), b'D' => mix(l, bk, 0.45), b'E' => o, b'e' => mix(o, wh, 0.5),
                    b'H' => mix(o, bk, 0.45), b'O' => o, b'L' => l, b'P' => pv, b'R' => t[3], b'r' => t[1],
                    _ => abgr(fx(q)),
                }
            };
            for (a, row) in s.rows.iter().enumerate() {
                for (c, q) in row.bytes().enumerate() {
                    if q == b'.' {
                        continue;
                    }
                    let ii = idx(x0 + c as i32, y0 + a as i32);
                    put!(ii, cm(q), if s.grows { FUN } else { PROP });
                    if q == b'F' {
                        self.flick.push(ii);
                    }
                    if s.blink && q == b'L' {
                        self.blink.push((ii, cm(q)));
                    }
                }
            }
            placed += 1;
            if s.r != 0 {
                lights.push(Light { x, y: if up { y0 + hh } else { y0 + 1 }, r: s.r, c: lc, hot: nm == "torch" || nm == "candle" });
            }
        }
        if self.dunes {
            // the sun
            let (sx, sy) = ((gw as f64 * 0.78) as i32, (gh as f64 * 0.14) as i32);
            for y in -3..=3 {
                for x in -3..=3 {
                    if x * x + y * y < 12 && self.at(sx + x, sy + y) == 0 {
                        let ii = ((sy + y) * gw + sx + x) as usize;
                        pc[ii] = abgr(0xfff8d0);
                        pp[ii] = PROP;
                    }
                }
            }
            lights.push(Light { x: sx, y: sy, r: 16, c: abgr(0xfff0b0), hot: false });
        }
        for i in 0..n {
            if pp[i] != 0 {
                self.cnt[self.m[i] as usize] -= 1;
                self.m[i] = pp[i];
                self.cnt[pp[i] as usize] += 1;
                self.sh[i] = self.pal(pc[i], 0, false);
                if self.bt[pp[i] as usize] != 0 {
                    self.grow.push((i, pp[i], self.sh[i]));
                }
            }
        }
        // settled liquids: surfaces (smoke and shimmer), bodies (bubbles), glowing surfaces light up, lava vents
        // smoke; ice gets its shading
        for i in gwu..n {
            let t = self.m[i];
            let (x, y) = ((i % gwu) as i32, (i / gwu) as i32);
            if t == ICE {
                let u = self.m[i - gwu];
                let u2 = if i >= 2 * gwu { self.m[i - 2 * gwu] } else { 0 };
                self.sh[i] = self.li[ICE as usize] + if u != ICE { 2 } else if u2 != ICE { ((x + y) & 1) as u16 } else { 0 };
                continue;
            }
            if self.kd[t as usize] != LIQUID {
                continue;
            }
            self.liq.push(i);
            if self.m[i - gwu] != 0 {
                continue;
            }
            self.surf.push(i);
            let ln = LIQUID_PHYSICS[(t - L0) as usize].0;
            if hot(ln) && x % 8 == 4 {
                lights.push(Light { x, y, r: 7, c: lq1(ln), hot: true });
            }
            if t == self.lav && r.next() < 0.08 {
                self.sources.push(Source { i: i - gwu, w: 1, t: SMK, p: 0.03 });
            }
        }
        // 5 stepped light
        let mut lc: Vec<u32> = Vec::new();
        for li in &lights {
            let ci = lc.iter().position(|&c| c == li.c).unwrap_or_else(|| {
                lc.push(li.c);
                lc.len() - 1
            });
            if ci > 60 {
                continue;
            }
            if self.lh.len() <= ci {
                self.lh.resize(ci + 1, 0);
            }
            if li.hot {
                self.lh[ci] = 1;
            }
            let lr = li.r;
            for yy in -lr..=lr {
                for xx in -lr..=lr {
                    let (x0, y0) = (li.x + xx, li.y + yy);
                    if x0 < 0 || y0 < 0 || x0 >= gw || y0 >= gh {
                        continue;
                    }
                    let dd = ((xx * xx + yy * yy) as f64).sqrt();
                    let lrf = lr as f64;
                    if dd > lrf {
                        continue;
                    }
                    let v = if dd < lrf * 0.4 { 3 } else if dd < lrf * 0.7 { 2 } else { 1 };
                    let ii = (y0 * gw + x0) as usize;
                    if v > self.lv[ii] {
                        self.lv[ii] = v;
                        self.lk[ii] = ci as u8;
                    }
                }
            }
        }
        self.lights = lights;
        // 6 background layers (far wall scrolls, near wall and clouds stay) and the lit palette lookup
        let wall: Vec<u32> = b.wall.iter().map(|&c| abgr(c)).collect();
        for j in 0..4 {
            self.pw[j] = self.pal(*wall.get(j).unwrap_or(&wall[1]), 2, false);
        }
        let nc = self.pal(wall[if sky { 4 } else { 2 }], 2, false);
        let cl = if wall.len() > 3 { self.pal(wall[3], 2, false) } else { nc };
        for y in 0..gh as usize {
            for x in 0..P {
                let (xf, yf, ghf) = (x as f64, y as f64, gh as f64);
                let odd = (x + y) & 1 != 0;
                let f = if sky {
                    let t2 = yf / ghf * 4.0;
                    let bd = t2.floor();
                    let mut f = 2f64.min(bd);
                    if t2 - bd > 0.85 && odd {
                        f = 2f64.min(bd + 1.0);
                    }
                    let c = nz.at(xf, yf * 2.0, 16.0, (P / 16) as i32) - yf / ghf * 0.25;
                    if c > 0.5 || (c > 0.47 && odd) { 3 } else { f as u8 }
                } else {
                    let fv = nz.at(xf, yf, 16.0, (P / 16) as i32);
                    (fv > 0.56 || (fv > 0.52 && odd)) as u8
                };
                self.fa[y * P + x] = f;
            }
        }
        for y in 0..gh {
            for x in 0..gw {
                let (xf, yf, ghf) = (x as f64, y as f64, gh as f64);
                let mut nr = if sky {
                    let near = if self.dunes {
                        yf > ghf * 0.4 + (xf * 0.04).sin() * ghf * 0.05 + (nz.at(xf, 9.0, 20.0, 0) - 0.5) * ghf * 0.1
                    } else {
                        yf > ghf * 0.8 + (xf * 0.05).sin() * ghf * 0.04
                    };
                    near as u8
                } else {
                    (nz.at(xf * 0.6 + 500.0, yf * 0.6 + 300.0, sz, 0) > b.density + 0.03) as u8
                };
                if self.open && yf > ghf * 0.9 + (xf * 0.2).sin() * 1.5 {
                    nr = 2;
                }
                self.bg[(y * gw + x) as usize] = match nr {
                    2 => cl,
                    1 => nc,
                    _ => FAR,
                };
            }
        }
        self.nl = lc.len().max(1);
        self.lh.resize(self.nl, 0);
        self.fo = vec![0; self.nl];
        self.lut = vec![0; self.pco.len() * self.nl * 4];
        for p in 0..self.pco.len() {
            for k in 0..self.nl {
                for lv in 0..4 {
                    let f = self.pfa[p] as usize;
                    self.lut[(p * self.nl + k) * 4 + lv] =
                        if lv != 0 && f != 0 { mix(self.pco[p], *lc.get(k).unwrap_or(&0), AM[lv] * FF[f]) } else { self.pco[p] };
                }
            }
        }
        for i in 0..n {
            if self.lv[i] != 0 && self.lh[self.lk[i] as usize] != 0 {
                self.hl[(i / gwu >> 4) * self.cw + (i % gwu >> 4)] = 1;
            }
        }
    }

    // 7 the living world
    fn rn(&mut self) -> u32 {
        let mut s = self.rs;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.rs = s;
        s
    }
    fn ch(&mut self, p: f64) -> bool {
        (self.rn() as f64) < p * 4294967296.0
    }
    /// wake the chunk of cell i (and the neighbour chunk when i is on its edge) for the next step
    fn wk(&mut self, i: usize) {
        let gw = self.w;
        let (x, y) = (i % gw, i / gw);
        let (cx, cy, cw) = (x >> 4, y >> 4, self.cw);
        let mut c = cy * cw + cx;
        let el = x & 15 == 0 && cx > 0;
        let er = x & 15 == 15 && cx < cw - 1;
        let row = |c: usize, nx: &mut Vec<u8>| {
            nx[c] = 1;
            if el {
                nx[c - 1] = 1;
            }
            if er {
                nx[c + 1] = 1;
            }
        };
        row(c, &mut self.nx);
        if y & 15 == 0 && cy > 0 {
            c -= cw;
            row(c, &mut self.nx);
        } else if y & 15 == 15 && cy < self.chh - 1 {
            c += cw;
            row(c, &mut self.nx);
        }
    }
    fn mv(&mut self, i: usize, j: usize) {
        self.m.swap(i, j);
        self.sh.swap(i, j);
        self.lf.swap(i, j);
        self.vy.swap(i, j);
        self.tk[i] = self.tick;
        self.tk[j] = self.tick;
        self.wk(i);
        self.wk(j);
    }
    fn set(&mut self, i: usize, t: u8) {
        self.cnt[self.m[i] as usize] -= 1;
        self.cnt[t as usize] += 1;
        self.m[i] = t;
        let len = self.ms[t as usize].len();
        if len != 0 {
            let k = self.rn() as usize % len;
            self.sh[i] = self.ms[t as usize][k];
        }
        let l0 = self.lf0[t as usize];
        self.lf[i] = if l0 != 0 { l0 / 2 + (self.rn() % l0 as u32) as u8 } else { 0 };
        self.vy[i] = 0;
        self.tk[i] = self.tick;
        self.wk(i);
    }
    fn room(&self, t: u8) -> bool {
        (self.cnt[t as usize] as f64) < self.bud[t as usize] as f64 * 1.5
    }
    fn lit(&mut self, i: usize) {
        if self.room(FIR) {
            let bt = self.bt[self.m[i] as usize];
            self.set(i, FIR);
            self.lf[i] = bt / 2 + (self.rn() % bt as u32) as u8;
        }
    }
    fn nbr(&self, i: usize, x: i32, y: i32, a: u32) -> Option<usize> {
        let gw = self.w;
        match a {
            0 => (y > 0).then(|| i - gw),
            1 => (y < self.gh - 1).then(|| i + gw),
            2 => (x > 0).then(|| i - 1),
            _ => (x < self.gw - 1).then(|| i + 1),
        }
    }
    /// can t move into a cell holding u (air, gas or a lighter liquid)
    fn pass(&self, t: u8, u: u8) -> bool {
        let k = self.kd[u as usize];
        u == 0 || k == GAS || (k == LIQUID && self.dn[u as usize] < self.dn[t as usize])
    }
    /// liquids that lava boils (not lava, not oil)
    fn cools(&self, u: u8) -> bool {
        self.kd[u as usize] == LIQUID && u != self.lav && u != self.oil
    }
    fn pt(&mut self, k: usize, x: i32, y: i32, c: u32) {
        let kd = &KINDS[k];
        let life = kd.life * (0.5 + self.ra.next());
        let ci = (self.ra.next() * kd.colors.len().max(1) as f64) as usize;
        let c = if kd.colors.is_empty() { c } else { abgr(kd.colors[ci]) };
        let id = (self.ra.next() * 99.0) as i32;
        self.ps.push(Particle { x: x as f64, y: y as f64, vx: kd.vx, vy: kd.vy, j: kd.j, g: kd.g, life, c, kind: k, id, dead: false });
    }
    fn fall(&mut self, i: usize, y: i32) {
        let v = if self.vy[i] < 6 { self.vy[i] + 1 } else { 6 };
        let gw = self.w;
        let (mut j, mut n) = (i + gw, 1);
        while n < v as i32 && y + n < self.gh - 1 {
            let u = self.m[j + gw];
            if u != 0 && self.kd[u as usize] != GAS {
                break;
            }
            j += gw;
            n += 1;
        }
        self.mv(i, j);
        self.vy[j] = v;
    }
    /// at rest: over budget, the surface evaporates
    fn rest(&mut self, i: usize, y: i32, t: u8) -> bool {
        self.vy[i] = 0;
        let d = self.dec[t as usize];
        if d != 0.0 && y > 0 && self.m[i - self.w] == 0 && self.ch(d as f64) {
            let to = if self.kd[t as usize] == LIQUID && t != self.lav && self.room(STM) { STM } else { 0 };
            self.set(i, to);
            return true;
        }
        false
    }
    fn side(&mut self) -> i32 {
        if self.rn() & 1 != 0 { 1 } else { -1 }
    }
    fn pow(&mut self, i: usize, x: i32, y: i32, t: u8) {
        if y == self.gh - 1 {
            if self.open {
                self.set(i, 0);
            }
            return;
        }
        let b = i + self.w;
        let u = self.m[b];
        if u == 0 || self.kd[u as usize] == GAS {
            return self.fall(i, y);
        }
        if self.kd[u as usize] == LIQUID && self.dn[u as usize] < self.dn[t as usize] {
            if self.ch(0.3) { self.mv(i, b) } else { self.wk(i) }
            return;
        }
        if self.rest(i, y, t) {
            return;
        }
        let mut d = self.side();
        for _ in 0..2 {
            if x + d >= 0 && x + d < self.gw && self.pass(t, self.m[(i as i32 + d) as usize]) && self.pass(t, self.m[(b as i32 + d) as usize]) {
                if self.ch(self.rp[t as usize] as f64) { self.mv(i, (b as i32 + d) as usize) } else { self.wk(i) }
                return;
            }
            d = -d;
        }
    }
    fn flow(&mut self, i: usize, x: i32, y: i32, t: u8) {
        if t == self.lav && self.ch(0.3) && self.lava(i, x, y) {
            return;
        }
        let gw = self.w;
        let b = i + gw;
        if y == self.gh - 1 {
            if self.open {
                return self.set(i, 0);
            }
        } else {
            let u = self.m[b];
            if u == 0 || self.kd[u as usize] == GAS {
                return self.fall(i, y);
            }
            if self.kd[u as usize] == LIQUID && self.dn[u as usize] < self.dn[t as usize] {
                return self.mv(i, b);
            }
            if self.vy[i] > 2 && self.kd[u as usize] == LIQUID && self.ps.len() < self.pm * 2 {
                self.pt(K_SPLASH, x, y - 1, self.lqc[t as usize]);
            }
            let mut d = self.side();
            for _ in 0..2 {
                if x + d >= 0 && x + d < self.gw && self.pass(t, self.m[(i as i32 + d) as usize]) && self.pass(t, self.m[(b as i32 + d) as usize]) {
                    return self.mv(i, (b as i32 + d) as usize);
                }
                d = -d;
            }
        }
        if self.rest(i, y, t) {
            return;
        }
        // up to `flow` cells (through air or lighter liquid) toward a drop seen within 8, or now and then wander
        let mut d = self.side();
        for _ in 0..2 {
            let (mut j, mut n, mut to, mut drop) = (i as i32, 0, -1i32, false);
            while n < 8 && x + d * (n + 1) >= 0 && x + d * (n + 1) < self.gw {
                if !self.pass(t, self.m[(j + d) as usize]) {
                    break;
                }
                j += d;
                n += 1;
                if n <= self.fw[t as usize] as i32 {
                    to = j;
                }
                if y < self.gh - 1 && self.pass(t, self.m[j as usize + gw]) {
                    drop = true;
                    break;
                }
            }
            if to >= 0 && (drop || (self.m[to as usize] == 0 && self.ch(0.04))) {
                return self.mv(i, to as usize);
            }
            d = -d;
        }
    }
    fn lava(&mut self, i: usize, x: i32, y: i32) -> bool {
        for a in 0..4 {
            let Some(n) = self.nbr(i, x, y, a) else { continue };
            let u = self.m[n];
            if self.cools(u) {
                let to = if self.room(STM) { STM } else { 0 };
                self.set(n, to);
                self.set(i, RUB);
                return true;
            }
            if u == ICE || u == SNW {
                self.set(n, self.wat);
            } else if self.bt[u as usize] != 0 {
                self.lit(n);
            }
        }
        if y > 0 && self.m[i - self.w] == 0 && self.ch(0.02) && self.ps.len() < self.pm * 2 {
            self.pt(K_EMBER, x, y - 1, 0);
        }
        false
    }
    fn gas(&mut self, i: usize, x: i32, y: i32, t: u8) {
        self.wk(i);
        if y == 0 || {
            self.lf[i] = self.lf[i].wrapping_sub(1);
            self.lf[i] == 0
        } {
            // steam may fall again as a drop
            let back = t == STM && y > 0 && (self.cnt[self.wat as usize] as f64) < self.bud[self.wat as usize] as f64 && self.ch(0.08);
            return self.set(i, if back { self.wat } else { 0 });
        }
        let d = (self.rn() % 3) as i32 - 1;
        let u = i - self.w;
        let ok = x + d >= 0 && x + d < self.gw;
        if ok && self.m[(u as i32 + d) as usize] == 0 {
            self.mv(i, (u as i32 + d) as usize)
        } else if self.m[u] == 0 {
            self.mv(i, u)
        } else if ok && self.m[(i as i32 + d) as usize] == 0 && self.ch(0.5) {
            self.mv(i, (i as i32 + d) as usize)
        }
    }
    fn burn(&mut self, i: usize, x: i32, y: i32) {
        self.wk(i);
        for a in 0..4 {
            let Some(n) = self.nbr(i, x, y, a) else { continue };
            let u = self.m[n];
            if self.bt[u as usize] != 0 {
                if self.ch(0.06) {
                    self.lit(n);
                }
            } else if self.cools(u) {
                self.set(n, STM);
                return self.set(i, SMK);
            } else if u == SNW || u == ICE {
                self.set(n, self.wat);
            }
        }
        if y > 0 && self.m[i - self.w] == 0 && self.ch(0.12) {
            self.set(i - self.w, SMK);
        }
        if self.ch(0.02) && self.ps.len() < self.pm * 2 {
            self.pt(K_EMBER, x, y - 1, 0);
        }
        self.lf[i] = self.lf[i].wrapping_sub(1);
        if self.lf[i] == 0 {
            let to = if self.ch(0.4) { ASH } else { SMK };
            self.set(i, to);
        }
    }
    fn sim(&mut self) {
        self.tick = self.tick % 255 + 1;
        std::mem::swap(&mut self.aw, &mut self.nx);
        self.nx.fill(0);
        let (gw, gh) = (self.gw, self.gh);
        let gwu = self.w;
        for t in SND as usize..NM {
            let (c, b) = (self.cnt[t] as f64, self.bud[t] as f64);
            let k = self.kd[t];
            self.dec[t] = if k > STILL && k < GAS && c > b { (0.3f64).min((c - b) / b * 6.0) as f32 } else { 0.0 };
        }
        // sources
        for j in 0..self.sources.len() {
            let Source { i: i0, w, t, p } = self.sources[j];
            if !self.room(t) {
                continue;
            }
            for k in 0..w {
                let i = i0 + k;
                if self.m[i] != 0 {
                    self.wk(i);
                } else if self.ch(p) {
                    self.set(i, t);
                }
            }
        }
        if !self.loose.is_empty() && self.ch(0.01) {
            let j = self.rn() as usize % self.loose.len();
            let i = self.loose.swap_remove(j);
            if self.m[i] == ROCK && self.m[i + gwu] == 0 {
                let s0 = self.sh[i];
                self.set(i, RUB);
                self.sh[i] = s0;
            }
        }
        if !self.grow.is_empty() && self.ch(0.2) {
            // regrowth
            let j = self.rn() as usize % self.grow.len();
            let (i, t, s) = self.grow[j];
            let (x, y) = ((i % gwu) as i32, (i / gwu) as i32);
            if self.m[i] == 0 {
                for k in 0..4 {
                    if let Some(n) = self.nbr(i, x, y, k) {
                        if self.kd[self.m[n] as usize] == STILL {
                            self.set(i, t);
                            self.sh[i] = s;
                            break;
                        }
                    }
                }
            }
        }
        if !self.flick.is_empty() && self.ch(0.05) {
            // torches light what burns
            let k = self.rn() as usize % self.flick.len();
            let i = self.flick[k];
            let (x, y) = ((i % gwu) as i32, (i / gwu) as i32);
            for k in 0..4 {
                if let Some(j) = self.nbr(i, x, y, k) {
                    if self.bt[self.m[j] as usize] != 0 {
                        self.lit(j);
                    }
                }
            }
        }
        if self.dunes {
            // wind
            for _ in 0..3 {
                let x = (self.rn() % (gw - 2) as u32) as i32 + 1;
                let mut y = 0;
                while y < gh - 1 && self.m[(y * gw + x) as usize] == 0 {
                    y += 1;
                }
                let i = (y * gw + x) as usize;
                if self.m[i] == SND && y > 1 {
                    let j = (i as i32 - gw + if self.tick & 64 != 0 { 1 } else { -1 }) as usize;
                    if self.m[j] == 0 && self.m[j - gwu] == 0 {
                        self.mv(i, j);
                    }
                }
            }
        }
        for _ in 0..3 {
            let c = self.rn() as usize % self.aw.len();
            self.aw[c] = 1;
        }
        let dir = self.tick & 1 != 0;
        let cw = self.cw;
        for y in (0..gh).rev() {
            let (cr, row) = ((y as usize >> 4) * cw, y as usize * gwu);
            for cc in 0..cw {
                let cx = if dir { cc } else { cw - 1 - cc };
                if self.aw[cr + cx] == 0 {
                    continue;
                }
                let (x0, x1) = (cx << 4, gwu.min((cx << 4) + 16));
                for q in 0..x1 - x0 {
                    let x = if dir { x0 + q } else { x1 - 1 - q };
                    let i = row + x;
                    let t = self.m[i];
                    if t == 0 || self.tk[i] == self.tick {
                        continue;
                    }
                    match self.kd[t as usize] {
                        STILL => {}
                        POWDER => self.pow(i, x as i32, y, t),
                        LIQUID => self.flow(i, x as i32, y, t),
                        GAS => self.gas(i, x as i32, y, t),
                        _ => self.burn(i, x as i32, y),
                    }
                }
            }
        }
    }

    // particles: ambient ones spawn by the biome; embers light what burns, snow and ash settle as powder
    fn spawn(&mut self, k: usize) {
        let mut s = KINDS[k].spawn;
        if (s == Spawn::Light && self.lights.is_empty()) || (s == Spawn::Surface && self.surf.is_empty()) {
            s = Spawn::Anywhere;
        }
        if s == Spawn::InLiquid && self.liq.is_empty() {
            return;
        }
        let gwu = self.w;
        for _ in 0..8 {
            let (x, y) = match s {
                Spawn::Light => {
                    let l = &self.lights[(self.ra.next() * self.lights.len() as f64) as usize];
                    let (lx, ly, lr) = (l.x, l.y, l.r as f64);
                    let x = lx + ((self.ra.next() - 0.5) * lr).floor() as i32;
                    (x, ly + ((self.ra.next() - 0.5) * lr).floor() as i32)
                }
                Spawn::Surface => {
                    let ii = self.surf[(self.ra.next() * self.surf.len() as f64) as usize];
                    ((ii % gwu) as i32, (ii / gwu) as i32 - 1)
                }
                Spawn::InLiquid => {
                    let ii = self.liq[(self.ra.next() * self.liq.len() as f64) as usize];
                    ((ii % gwu) as i32, (ii / gwu) as i32)
                }
                _ => {
                    let x = (self.ra.next() * self.gw as f64) as i32;
                    let span = if s == Spawn::Top { self.gh as f64 * 0.3 } else { self.gh as f64 };
                    (x, (self.ra.next() * span).floor() as i32)
                }
            };
            if x < 0 || y < 0 || x >= self.gw || y >= self.gh {
                continue;
            }
            let ii = (y * self.gw + x) as usize;
            let t = self.m[ii];
            if if s == Spawn::InLiquid { self.kd[t as usize] != LIQUID } else { t != 0 } {
                continue;
            }
            self.pt(k, x, y, self.lqc[t as usize]);
            return;
        }
    }
    fn parts(&mut self) {
        self.fr += 1;
        if self.ps.len() < self.pm && !self.xs.is_empty() {
            for _ in 0..2 {
                let k = self.xs[(self.ra.next() * self.xs.len() as f64) as usize];
                self.spawn(k);
            }
        }
        let gw = self.gw;
        for j in (0..self.ps.len()).rev() {
            let (px, py) = (self.ps[j].x.floor() as i32, self.ps[j].y.floor() as i32);
            let k = self.ps[j].kind;
            let jx = (self.ra.next() - 0.5) * self.ps[j].j;
            let jy = if k == K_SNOW || k == K_PETAL { 0.0 } else { (self.ra.next() - 0.5) * self.ps[j].j * 0.5 };
            let p = &mut self.ps[j];
            p.x += p.vx + jx;
            p.y += p.vy + jy;
            p.vy += p.g;
            p.life -= 1.0;
            let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
            if p.life <= 0.0 || x < 0 || y < 0 || x >= gw || y >= self.gh {
                p.dead = true;
                continue;
            }
            let i = (y * gw + x) as usize;
            let t = self.m[i];
            let hit = if k == K_BUBBLE { self.kd[t as usize] != LIQUID } else { t != 0 && self.kd[t as usize] != GAS };
            if hit {
                let u = if k == K_SNOW { SNW } else { ASH };
                if k == K_EMBER && self.bt[t as usize] != 0 {
                    self.lit(i);
                } else if (k == K_SNOW || k == K_ASH) && py >= 0 {
                    let pi = (py * gw + px) as usize;
                    if self.m[pi] == 0 && self.room(u) {
                        self.set(pi, u);
                    }
                }
                self.ps[j].dead = true;
            }
        }
        self.ps.retain(|p| !p.dead);
    }

    // paint: only chunks that changed (or hold liquid surfaces, which shimmer, or hot light on a flicker frame);
    // all of it when the wall layer scrolls; and last frame's overlay pixels (particles, glints, flames, streaks)
    // are restored first
    fn tint(&mut self, i: usize, x: i32, y: i32) -> u8 {
        let gwu = self.w;
        let t = self.m[i];
        let k = self.kd[t as usize];
        let mut sv = 0;
        let s = if k == LIQUID {
            let a = if y > 0 { self.m[i - gwu] } else { 0 };
            let q = self.li[t as usize];
            sv = (a == 0 || self.kd[a as usize] == GAS) as u8;
            if a != t {
                if sv != 0 { if ((x * 3 + self.fr) >> 1) % 6 != 0 { q + 1 } else { q + 2 } } else { q + 1 }
            } else if y > 1 && self.m[i - 2 * gwu] != t {
                q + ((x + y) & 1) as u16
            } else {
                q
            }
        } else if k == FIRE {
            self.fp + (((i as i32 * 7 + self.fr * 5) >> 2) & 3) as u16
        } else if t != 0 && (k != GAS || (x + y + self.fr) & 1 != 0) {
            self.sh[i] // gas on a checker
        } else {
            let s = self.bg[i];
            if s == FAR { self.pw[self.fa[y as usize * P + ((x + self.ox) & 127) as usize] as usize] } else { s }
        };
        let mut l = self.lv[i];
        let lk = self.lk[i] as usize;
        if l != 0 {
            l -= self.fo[lk];
        }
        self.buf[i] = self.lut[(s as usize * self.nl + lk) * 4 + l as usize];
        sv
    }
    fn over(&mut self, i: usize, c: u32) {
        self.buf[i] = c;
        self.olay.push(i);
    }
    fn paint(&mut self) {
        let gwu = self.w;
        let (gw, gh) = (gwu as i32, self.gh);
        let full = self.fr / 14 != self.ox;
        let fl3 = self.fr % 3 == 0;
        self.ox = self.fr / 14;
        if fl3 {
            // hot lights flicker
            for k in 0..self.nl {
                self.fo[k] = (self.lh[k] != 0 && self.ra.next() < 0.35) as u8;
            }
        }
        let olay = std::mem::take(&mut self.olay);
        for &i in &olay {
            self.tint(i, (i % gwu) as i32, (i / gwu) as i32);
        }
        self.olay = olay;
        self.olay.clear();
        for c in 0..self.cw * self.chh {
            if !(full || self.nx[c] != 0 || self.sf[c] != 0 || (fl3 && self.hl[c] != 0)) {
                continue;
            }
            let (x0, y0) = (((c % self.cw) << 4) as i32, ((c / self.cw) << 4) as i32);
            let (x1, y1) = (gw.min(x0 + 16), gh.min(y0 + 16));
            let mut sv = 0;
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * gw + x) as usize;
                    sv |= self.tint(i, x, y);
                    // a fast fall streaks
                    let v = self.vy[i] as i32;
                    if v > 1 {
                        let mut j = 1;
                        while j < v && j <= y && self.m[i - j as usize * gwu] == 0 {
                            let c = self.buf[i];
                            self.over(i - j as usize * gwu, c);
                            j += 1;
                        }
                    }
                }
            }
            self.sf[c] = sv;
        }
        for j in 0..self.flick.len() {
            let i = self.flick[j];
            if self.m[i] == PROP {
                let c = self.fc[(self.ra.next() * 4.0) as usize];
                self.over(i, c);
            }
        }
        for j in 0..self.blink.len() {
            let (i, c) = self.blink[j];
            if ((self.fr + i as i32) >> 3) & 1 != 0 {
                self.over(i, mix(c, abgr(0), 0.7));
            }
        }
        let b = self.biome;
        let glints = if !b.glints { 0 } else if b.veins != 0.0 { 1 } else { 2 };
        for _ in 0..glints {
            if self.glint.is_empty() {
                break;
            }
            let i = self.glint[(self.ra.next() * self.glint.len() as f64) as usize];
            if self.m[i] == ROCK {
                self.over(i, abgr(0xffffff));
            }
        }
        for j in 0..self.ps.len() {
            let p = &self.ps[j];
            if (KINDS[p.kind].blinks && ((self.fr + p.id) >> 2) % 3 == 0) || p.c == 0 {
                continue;
            }
            let (i, c) = ((p.y.floor() as i32 * gw + p.x.floor() as i32) as usize, p.c);
            self.over(i, c);
        }
    }
}
