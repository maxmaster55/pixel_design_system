#!/usr/bin/env node
// Soak-test and time the living world (core/noitaworld.js) headless, one world per biome.
//   node tools/worldsim.mjs [--seed S] [--size 640x360] [--minutes 30] [--fps 20] [--biome KEY]
// For every biome (or just --biome) it simulates --minutes of frames at --fps and reports:
//   ms/step  mean and 95th percentile of step() (simulation + particles + paint) and the make() time
//   alive    the share of pixels that change from one frame to the next (0 = a still picture)
//   counts   each moving material's lowest and highest cell count against its budget
// It fails (exit 1) when a material passes 1.5x its budget plus slack, a liquid that has a source dries
// up, a world stops animating, or the same seed gives a different frame. Uses only node's standard library.
import { createRequire } from "node:module";

const { NoitaWorld } = (createRequire(import.meta.url)("../core/noitaworld.js"), globalThis);

const opts = { seed: "alchemy", size: "640x360", minutes: "30", fps: "20", biome: "" };
const argv = process.argv.slice(2);
for (let i = 0; i < argv.length; i++) {
  const m = /^--(seed|size|minutes|fps|biome)$/.exec(argv[i]);
  if (!m) { console.error("usage: node tools/worldsim.mjs [--seed S] [--size WxH] [--minutes N] [--fps N] [--biome KEY]"); process.exit(2); }
  opts[m[1]] = argv[++i];
}
const [W, H] = opts.size.split("x").map(Number);
const steps = Math.round(Number(opts.minutes) * 60 * Number(opts.fps));
const names = NoitaWorld.materials;
const moving = names.map((n, i) => i).filter((i) => i >= names.indexOf("sand")); // powders, gases, fire, liquids
const liquids = names.map((n, i) => i).filter((i) => i > names.indexOf("fire"));
const biomes = opts.biome ? [opts.biome] : NoitaWorld.biomes.map((b) => b.key);

function hash(buf) { let h = 2166136261; for (let i = 0; i < buf.length; i += 7) h = Math.imul(h ^ buf[i], 16777619); return h >>> 0; }

let failed = 0;
for (const biome of biomes) {
  const t0 = performance.now();
  const w = NoitaWorld.make(W, H, { seed: opts.seed, biome });
  const makeMs = performance.now() - t0;
  const start = Int32Array.from(w.count), lo = Int32Array.from(w.count), hi = Int32Array.from(w.count);
  const times = new Float64Array(steps);
  let prev = Uint32Array.from(w.buf), changed = 0, frames = 0;
  for (let s = 0; s < steps; s++) {
    const a = performance.now();
    w.step();
    times[s] = performance.now() - a;
    for (const t of moving) { lo[t] = Math.min(lo[t], w.count[t]); hi[t] = Math.max(hi[t], w.count[t]); }
    if (s % 50 === 0) { let d = 0; for (let i = 0; i < w.buf.length; i++) if (w.buf[i] !== prev[i]) d++; changed += d / w.buf.length; frames++; prev.set(w.buf); }
  }
  const sorted = Array.from(times).sort((a, b) => a - b);
  const mean = times.reduce((a, b) => a + b, 0) / steps, p95 = sorted[Math.floor(steps * 0.95)];
  const alive = changed / frames;
  const problems = [];
  const counts = [];
  for (const t of moving) {
    if (!hi[t]) continue;
    const cap = w.budget[t] * 1.5 + 64;
    counts.push(`${names[t]} ${lo[t]}-${hi[t]}/${Math.round(w.budget[t])}`);
    if (hi[t] > cap) problems.push(`${names[t]} reached ${hi[t]} > ${Math.round(cap)}`);
  }
  for (const t of liquids) if (start[t] > 50 && w.count[t] < start[t] * 0.25) problems.push(`${names[t]} drained ${start[t]} -> ${w.count[t]}`);
  if (alive < 0.0005) problems.push(`still: ${(alive * 100).toFixed(3)}% of pixels change`);
  // determinism: the same seed, made again and run 300 frames, paints the same picture
  const x = NoitaWorld.make(W, H, { seed: opts.seed, biome }), y = NoitaWorld.make(W, H, { seed: opts.seed, biome });
  for (let s = 0; s < 300; s++) { x.step(); y.step(); }
  if (hash(x.buf) !== hash(y.buf)) problems.push("not deterministic");
  failed += problems.length ? 1 : 0;
  console.log(`${biome.padEnd(8)} make ${makeMs.toFixed(0)} ms  step ${mean.toFixed(2)} ms (p95 ${p95.toFixed(2)})  alive ${(alive * 100).toFixed(2)}%  ${counts.join(", ")}${problems.length ? "  FAIL: " + problems.join("; ") : ""}`);
}
console.log(`${biomes.length} worlds, ${W}x${H}, ${steps} steps each (${opts.minutes} min at ${opts.fps} fps): ${failed ? failed + " failed" : "all within bounds"}`);
process.exit(failed ? 1 : 0);
