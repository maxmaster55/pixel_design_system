#!/usr/bin/env node
// Render one frame of a seeded Noita world (core/noitaworld.js) to a PNG, for a desktop wallpaper.
//   node tools/wallpaper.mjs [--seed S] [--biome KEY] [--cell N] [--frames N] WIDTHxHEIGHT OUT.png
//   node tools/wallpaper.mjs --seed max-l5 --biome jungle 1920x1080 jungle.png
// seed   any text or number; the same seed always paints the same world (default: glowgrid)
// biome  a key from tokens.json world.biomes; left out, the seed picks one
// cell   screen pixels per world pixel (default 3); the PNG is exactly WIDTHxHEIGHT
// frames extra animation steps after the world settles (default 0): moves sand, particles and flicker
// Uses only node's standard library.
import { createRequire } from "node:module";
import { writeFileSync } from "node:fs";
import { deflateSync, crc32 } from "node:zlib";

const { NoitaWorld } = (createRequire(import.meta.url)("../core/noitaworld.js"), globalThis);

const opts = { seed: "glowgrid", biome: undefined, cell: 3, frames: 0 };
const pos = [];
const argv = process.argv.slice(2);
for (let i = 0; i < argv.length; i++) {
  const m = /^--(seed|biome|cell|frames)$/.exec(argv[i]);
  if (m) opts[m[1]] = argv[++i]; else pos.push(argv[i]);
}
const size = /^(\d+)x(\d+)$/.exec(pos[0] ?? "");
const cell = Math.max(1, Math.floor(Number(opts.cell)));
if (!size || !pos[1] || !(cell >= 1)) {
  console.error("usage: node tools/wallpaper.mjs [--seed S] [--biome KEY] [--cell N] [--frames N] WIDTHxHEIGHT OUT.png");
  process.exit(2);
}
const [W, H] = [Number(size[1]), Number(size[2])];
if (opts.biome && !NoitaWorld.biomes.some((b) => b.key === opts.biome)) {
  console.error(`unknown biome '${opts.biome}'. Biomes: ${NoitaWorld.biomes.map((b) => b.key).join(", ")}`);
  process.exit(2);
}

const world = NoitaWorld.make(Math.ceil(W / cell), Math.ceil(H / cell), { seed: opts.seed, biome: opts.biome });
for (let i = 0; i < Number(opts.frames); i++) world.step();

// scale the world up by `cell` (nearest neighbour) into raw PNG scanlines: a filter byte, then RGBA
const px = new Uint8Array(world.buf.buffer, world.buf.byteOffset, world.buf.byteLength); // Uint32 ABGR = bytes R,G,B,A
const raw = Buffer.alloc((W * 4 + 1) * H);
for (let y = 0; y < H; y++) {
  const row = y * (W * 4 + 1);
  const src = Math.floor(y / cell) * world.w;
  for (let x = 0; x < W; x++) {
    const s = (src + Math.floor(x / cell)) * 4;
    raw.set(px.subarray(s, s + 4), row + 1 + x * 4);
  }
}

function chunk(type, data) {
  const head = Buffer.alloc(8);
  head.writeUInt32BE(data.length, 0);
  head.write(type, 4, "ascii");
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([head.subarray(4), data])), 0);
  return Buffer.concat([head, data, crc]);
}
const ihdr = Buffer.alloc(13);
ihdr.writeUInt32BE(W, 0);
ihdr.writeUInt32BE(H, 4);
ihdr.set([8, 6, 0, 0, 0], 8); // 8 bit, RGBA, deflate, no filter, no interlace
writeFileSync(pos[1], Buffer.concat([
  Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
  chunk("IHDR", ihdr), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0)),
]));
const info = NoitaWorld.info(opts.seed, opts.biome);
console.log(`${pos[1]}: ${W}x${H}, seed ${opts.seed}, biome ${info.key} (${info.name})`);
