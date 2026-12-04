//! noitaworld: render seeded worlds to PNG and soak-test the living world headless.
//!
//!   noitaworld png [--seed S] [--biome KEY] [--cell N] [--frames N] [--sequence N] WIDTHxHEIGHT OUT.png
//!     seed     any text or number; the same seed always paints the same world (default: glowgrid)
//!     biome    a key from tokens.json world.biomes; left out, the seed picks one
//!     cell     screen pixels per world pixel (default 3); the PNG is exactly WIDTHxHEIGHT
//!     frames   extra animation steps after the world settles (default 0)
//!     sequence write N consecutive frames as OUT-000.png, OUT-001.png ... (for preview clips)
//!   noitaworld soak [--seed S] [--size 640x360] [--minutes 30] [--fps 20] [--biome KEY]
//!     For every biome (or just --biome) simulate --minutes of frames at --fps and report ms/step (mean, p95),
//!     how much of the picture moves, and each moving material's lowest/highest count against its budget.
//!     Fails (exit 1) when a material passes 1.5x its budget plus slack, a liquid with a source dries up, a
//!     world stops animating, or the same seed gives a different frame.
use noitaworld::{materials, seed, World, BIOMES};
use std::{collections::HashMap, process::exit, time::Instant};

fn usage() -> ! {
    eprintln!(
        "usage: noitaworld png [--seed S] [--biome KEY] [--cell N] [--frames N] [--sequence N] WIDTHxHEIGHT OUT.png\n       \
         noitaworld soak [--seed S] [--size WxH] [--minutes N] [--fps N] [--biome KEY]"
    );
    exit(2)
}

/// `--flag value` options (only the allowed ones) and positional arguments.
fn parse(args: &[String], allowed: &[&str]) -> (HashMap<String, String>, Vec<String>) {
    let (mut o, mut pos) = (HashMap::new(), Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.strip_prefix("--") {
            Some(k) if allowed.contains(&k) => {
                o.insert(k.to_string(), it.next().cloned().unwrap_or_else(|| usage()));
            }
            Some(_) => usage(),
            None => pos.push(a.clone()),
        }
    }
    (o, pos)
}

fn size(s: &str) -> (usize, usize) {
    let (w, h) = s.split_once('x').unwrap_or_else(|| usage());
    match (w.parse(), h.parse()) {
        (Ok(w), Ok(h)) if w > 0 && h > 0 => (w, h),
        _ => usage(),
    }
}

fn num<T: std::str::FromStr>(o: &HashMap<String, String>, k: &str, default: T) -> T {
    o.get(k).map_or(Some(default), |v| v.parse().ok()).unwrap_or_else(|| usage())
}

fn check_biome(b: Option<&str>) {
    if let Some(b) = b {
        if !BIOMES.iter().any(|x| x.key == b) {
            let keys: Vec<_> = BIOMES.iter().map(|x| x.key).collect();
            eprintln!("unknown biome '{b}'. Biomes: {}", keys.join(", "));
            exit(2);
        }
    }
}

/// Scale the world up by `cell` (nearest neighbour) to exactly w x h and write an RGBA PNG.
fn write_png(world: &World, w: usize, h: usize, cell: usize, path: &str) {
    let src = world.buf();
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let row = y / cell * world.w;
        for x in 0..w {
            rgba.extend_from_slice(&src[row + x / cell].to_le_bytes()); // ABGR = bytes R, G, B, A
        }
    }
    let file = std::fs::File::create(path).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        exit(1)
    });
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let res = enc.write_header().and_then(|mut wr| wr.write_image_data(&rgba));
    if let Err(e) = res {
        eprintln!("{path}: {e}");
        exit(1);
    }
}

fn png(args: &[String]) {
    let (o, pos) = parse(args, &["seed", "biome", "cell", "frames", "sequence"]);
    if pos.len() != 2 {
        usage();
    }
    let (w, h) = size(&pos[0]);
    let cell: usize = num(&o, "cell", 3).max(1);
    let (frames, sequence): (u32, u32) = (num(&o, "frames", 0), num(&o, "sequence", 0));
    let seed_text = o.get("seed").map_or("glowgrid", String::as_str);
    let biome = o.get("biome").map(String::as_str);
    check_biome(biome);
    let mut world = World::new(w.div_ceil(cell), h.div_ceil(cell), seed(seed_text), biome, 40);
    for _ in 0..frames {
        world.step();
    }
    let b = world.biome();
    if sequence == 0 {
        write_png(&world, w, h, cell, &pos[1]);
        println!("{}: {w}x{h}, seed {seed_text}, biome {} ({})", pos[1], b.key, b.name);
        return;
    }
    let stem = pos[1].strip_suffix(".png").unwrap_or(&pos[1]);
    for k in 0..sequence {
        write_png(&world, w, h, cell, &format!("{stem}-{k:03}.png"));
        world.step();
    }
    println!("{stem}-000..{:03}.png: {sequence} frames {w}x{h}, seed {seed_text}, biome {} ({})", sequence - 1, b.key, b.name);
}

fn hash(buf: &[u32]) -> u32 {
    buf.iter().step_by(7).fold(2166136261u32, |h, &v| (h ^ v).wrapping_mul(16777619))
}

fn soak(args: &[String]) {
    let (o, pos) = parse(args, &["seed", "size", "minutes", "fps", "biome"]);
    if !pos.is_empty() {
        usage();
    }
    let (w, h) = size(o.get("size").map_or("640x360", String::as_str));
    let (minutes, fps): (f64, f64) = (num(&o, "minutes", 30.0), num(&o, "fps", 20.0));
    let seed_text = o.get("seed").map_or("alchemy", String::as_str);
    let s = seed(seed_text);
    let steps = (minutes * 60.0 * fps).round() as usize;
    let names = materials();
    let sand = names.iter().position(|&n| n == "sand").unwrap_or(0);
    let fire = names.iter().position(|&n| n == "fire").unwrap_or(0);
    let biome = o.get("biome").map(String::as_str);
    check_biome(biome);
    let keys: Vec<&str> = biome.map_or_else(|| BIOMES.iter().map(|b| b.key).collect(), |b| vec![b]);
    let mut failed = 0;
    for key in &keys {
        let t0 = Instant::now();
        let mut wd = World::new(w, h, s, Some(key), 40);
        let make_ms = t0.elapsed().as_secs_f64() * 1e3;
        let start = wd.count().to_vec();
        let (mut lo, mut hi) = (start.clone(), start.clone());
        let mut times = Vec::with_capacity(steps);
        let (mut prev, mut changed, mut samples) = (wd.buf().to_vec(), 0.0, 0);
        for k in 0..steps {
            let a = Instant::now();
            wd.step();
            times.push(a.elapsed().as_secs_f64() * 1e3);
            for t in sand..names.len() {
                lo[t] = lo[t].min(wd.count()[t]);
                hi[t] = hi[t].max(wd.count()[t]);
            }
            if k % 50 == 0 {
                let d = wd.buf().iter().zip(&prev).filter(|(a, b)| a != b).count();
                changed += d as f64 / prev.len() as f64;
                samples += 1;
                prev.copy_from_slice(wd.buf());
            }
        }
        let mean = times.iter().sum::<f64>() / steps.max(1) as f64;
        times.sort_by(f64::total_cmp);
        let p95 = times.get(steps * 95 / 100).copied().unwrap_or(0.0);
        let alive = if samples > 0 { changed / samples as f64 } else { 0.0 };
        let (mut problems, mut counts) = (Vec::new(), Vec::new());
        for t in sand..names.len() {
            if hi[t] == 0 {
                continue;
            }
            let bud = wd.budget()[t] as f64;
            counts.push(format!("{} {}-{}/{}", names[t], lo[t], hi[t], bud.round()));
            if hi[t] as f64 > bud * 1.5 + 64.0 {
                problems.push(format!("{} reached {} > {}", names[t], hi[t], (bud * 1.5 + 64.0).round()));
            }
        }
        for t in fire + 1..names.len() {
            if start[t] > 50 && (wd.count()[t] as f64) < start[t] as f64 * 0.25 {
                problems.push(format!("{} drained {} -> {}", names[t], start[t], wd.count()[t]));
            }
        }
        if alive < 0.0005 {
            problems.push(format!("still: {:.3}% of pixels change", alive * 100.0));
        }
        // determinism: the same seed, made again and run 300 frames, paints the same picture
        let (mut x, mut y) = (World::new(w, h, s, Some(key), 40), World::new(w, h, s, Some(key), 40));
        for _ in 0..300 {
            x.step();
            y.step();
        }
        if hash(x.buf()) != hash(y.buf()) {
            problems.push("not deterministic".into());
        }
        failed += !problems.is_empty() as usize;
        let fail = if problems.is_empty() { String::new() } else { format!("  FAIL: {}", problems.join("; ")) };
        println!(
            "{key:<8} make {make_ms:.0} ms  step {mean:.2} ms (p95 {p95:.2})  alive {:.2}%  {}{fail}",
            alive * 100.0,
            counts.join(", ")
        );
    }
    let verdict = if failed > 0 { format!("{failed} failed") } else { "all within bounds".into() };
    println!("{} worlds, {w}x{h}, {steps} steps each ({minutes} min at {fps} fps): {verdict}", keys.len());
    exit((failed > 0) as i32);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("png") => png(&args[1..]),
        Some("soak") => soak(&args[1..]),
        _ => usage(),
    }
}
