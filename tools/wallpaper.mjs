#!/usr/bin/env node
// Render a seeded Noita world (core/noitaworld.js) as a desktop wallpaper: one PNG frame, or the living world
// streamed frame by frame.
//   node tools/wallpaper.mjs [--seed S] [--biome KEY] [--cell N] [--frames N] WIDTHxHEIGHT OUT.png
//   node tools/wallpaper.mjs --live [--fps N] [--battery-fps N] [--seed S] [--biome KEY] [--cell N] [--frames N] WIDTHxHEIGHT
//   node tools/wallpaper.mjs --seed max-l5 --biome jungle 1920x1080 jungle.png
// seed   any text or number; the same seed always paints the same world (default: glowgrid)
// biome  a key from tokens.json world.biomes; left out, the seed picks one
// cell   screen pixels per world pixel (default 3); the PNG is exactly WIDTHxHEIGHT
// frames PNG: simulation steps after the world settles (default 0). --live: stop after N frames (default: never)
// --live writes raw RGBA frames of the world grid, ceil(WIDTH/cell) x ceil(HEIGHT/cell) pixels each, to stdout at
//        --fps (default 20), or --battery-fps (default 6) while no mains power is online. A player scales them up
//        with nearest-neighbour filtering (see kit/desktop/README.md). When the reader stops reading (paused or
//        hidden) the writes block and the simulation waits with them.
// Uses only node's standard library.
import { createRequire } from "node:module";
import { writeFileSync, writeSync, readdirSync, readFileSync } from "node:fs";
import { deflateSync, crc32 } from "node:zlib";

const { NoitaWorld } = (createRequire(import.meta.url)("../core/noitaworld.js"), globalThis);

const opts = { seed: "glowgrid", biome: undefined, cell: 3, frames: 0, fps: 20, "battery-fps": 6, live: false };
const pos = [];
const argv = process.argv.slice(2);
for (let i = 0; i < argv.length; i++) {
  const m = /^--(seed|biome|cell|frames|fps|battery-fps|live)$/.exec(argv[i]);
  if (!m) pos.push(argv[i]);
  else if (m[1] === "live") opts.live = true;
  else opts[m[1]] = argv[++i];
}
const size = /^(\d+)x(\d+)$/.exec(pos[0] ?? "");
const cell = Math.max(1, Math.floor(Number(opts.cell)));
if (!size || !(opts.live || pos[1]) || !(cell >= 1)) {
  console.error("usage: node tools/wallpaper.mjs [--seed S] [--biome KEY] [--cell N] [--frames N] WIDTHxHEIGHT OUT.png\n" +
    "       node tools/wallpaper.mjs --live [--fps N] [--battery-fps N] [--seed S] [--biome KEY] [--cell N] [--frames N] WIDTHxHEIGHT");
  process.exit(2);
}
const [W, H] = [Number(size[1]), Number(size[2])];
if (opts.biome && !NoitaWorld.biomes.some((b) => b.key === opts.biome)) {
  console.error(`unknown biome '${opts.biome}'. Biomes: ${NoitaWorld.biomes.map((b) => b.key).join(", ")}`);
  process.exit(2);
}

const world = NoitaWorld.make(Math.ceil(W / cell), Math.ceil(H / cell), { seed: opts.seed, biome: opts.biome });
const info = NoitaWorld.info(opts.seed, opts.biome);
const bytes = new Uint8Array(world.buf.buffer, world.buf.byteOffset, world.buf.byteLength); // Uint32 ABGR = bytes R,G,B,A

if (opts.live) live(); else png();

// true while a mains supply (AC adapter) is online, or when the machine reports none at all (a desktop)
function onMains() {
  let mains = 0, online = 0;
  try {
    for (const d of readdirSync("/sys/class/power_supply")) {
      const at = (f) => readFileSync(`/sys/class/power_supply/${d}/${f}`, "utf8").trim();
      if (at("type") !== "Mains") continue;
      mains++;
      if (at("online") === "1") online++;
    }
  } catch { return true; }
  return !mains || online > 0;
}

function live() {
  const limit = Number(opts.frames) || Infinity, nap = new Int32Array(new SharedArrayBuffer(4));
  let fps = Number(opts.fps), frames = 0, next = performance.now(), power = 0;
  console.error(`live: ${world.w}x${world.h} RGBA frames, seed ${opts.seed}, biome ${info.key} (${info.name})`);
  const tick = () => {
    if (performance.now() >= power) { fps = Number(onMains() ? opts.fps : opts["battery-fps"]); power = performance.now() + 10000; }
    world.step();
    for (let off = 0; off < bytes.length;) {
      try { off += writeSync(1, bytes, off, bytes.length - off); } catch (e) {
        if (e.code === "EAGAIN") { Atomics.wait(nap, 0, 0, 5); continue; } // the reader is behind: wait for it
        if (e.code === "EPIPE") process.exit(0); // the player is gone
        throw e;
      }
    }
    if (++frames >= limit) return;
    next = Math.max(next + 1000 / fps, performance.now() - 1000 / fps); // keep the beat, never race to catch up
    setTimeout(tick, Math.max(0, next - performance.now()));
  };
  tick();
}

function png() {
  for (let i = 0; i < Number(opts.frames); i++) world.step();
  // scale the world up by `cell` (nearest neighbour) into raw PNG scanlines: a filter byte, then RGBA
  const raw = Buffer.alloc((W * 4 + 1) * H);
  for (let y = 0; y < H; y++) {
    const row = y * (W * 4 + 1);
    const src = Math.floor(y / cell) * world.w;
    for (let x = 0; x < W; x++) {
      const s = (src + Math.floor(x / cell)) * 4;
      raw.set(bytes.subarray(s, s + 4), row + 1 + x * 4);
    }
  }
  const chunk = (type, data) => {
    const head = Buffer.alloc(8);
    head.writeUInt32BE(data.length, 0);
    head.write(type, 4, "ascii");
    const crc = Buffer.alloc(4);
    crc.writeUInt32BE(crc32(Buffer.concat([head.subarray(4), data])), 0);
    return Buffer.concat([head, data, crc]);
  };
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(W, 0);
  ihdr.writeUInt32BE(H, 4);
  ihdr.set([8, 6, 0, 0, 0], 8); // 8 bit, RGBA, deflate, no filter, no interlace
  writeFileSync(pos[1], Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk("IHDR", ihdr), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0)),
  ]));
  console.log(`${pos[1]}: ${W}x${H}, seed ${opts.seed}, biome ${info.key} (${info.name})`);
}
