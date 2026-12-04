//! noitaworld-wallpaper: the living Glowgrid world as a Wayland wallpaper (wlr-layer-shell, background layer).
//!
//!   noitaworld-wallpaper [--seed S] [--biome KEY] [--cell N] [--fps N] [--battery-fps N] [--pause-below PCT] [--stats]
//!     seed         world seed (default alchemy); biome: a tokens.json world biome key (default: the seed picks)
//!     cell         screen pixels per world cell (default 3)
//!     fps          steps per second on mains power (default 20)
//!     battery-fps  steps per second on battery (default 8)
//!     pause-below  on battery below this charge (%), hold a still frame (default 15)
//!     stats        every 10 s, log each surface's state, frames shown per second and mean step time
//!
//! One surface per output. Each step the world grid (640x360 for 1080p at cell 3) is uploaded as a GL texture and
//! drawn with nearest sampling on the GPU the compositor uses (Mesa EGL only, see gl.rs); without GL it is painted
//! on the CPU into full-size wl_shm buffers instead. Each surface runs the explicit `Run` state machine below: it
//! steps only while the compositor keeps answering frame callbacks, so it stops when the output is off, locked or
//! fully covered.
use noitaworld::{seed, World};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    delegate_compositor, delegate_layer, delegate_output, delegate_registry, delegate_shm,
    output::{OutputHandler, OutputState},
    reexports::{
        calloop::EventLoop,
        calloop_wayland_source::WaylandSource,
        client::{
            globals::registry_queue_init,
            protocol::{wl_output, wl_shm, wl_surface},
            Connection, Proxy, QueueHandle,
        },
    },
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    shell::{
        wlr_layer::{Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure},
        WaylandSurface,
    },
    shm::{
        slot::{Buffer, SlotPool},
        Shm, ShmHandler,
    },
};
use std::time::{Duration, Instant};

mod gl;

/// How often the power supply is read.
const POWER_POLL: Duration = Duration::from_secs(5);
/// How often --stats reports.
const STATS_EVERY: Duration = Duration::from_secs(10);
/// A frame callback slower than this means the compositor is not showing the surface (covered, off, locked).
const LATE: Duration = Duration::from_millis(1000);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Power {
    Mains,
    Battery,
    /// on battery below --pause-below
    Low,
}

/// A surface's lifecycle. All behaviour (step rate, whether to draw) follows from this one value.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Run {
    /// mains power: full rate
    Running,
    /// on battery: low rate
    Throttled,
    /// battery low: a still frame, nothing simulated
    Paused,
    /// the compositor stopped answering frame callbacks: nothing simulated until it answers again
    Covered(Power),
}

#[derive(Clone, Copy, Debug)]
enum Event {
    PowerIs(Power),
    /// a frame callback has not come back within LATE
    FrameLate,
    /// a frame callback came back
    FrameShown,
}

impl Run {
    fn on_power(p: Power) -> Run {
        match p {
            Power::Mains => Run::Running,
            Power::Battery => Run::Throttled,
            Power::Low => Run::Paused,
        }
    }
    fn power(self) -> Power {
        match self {
            Run::Running => Power::Mains,
            Run::Throttled => Power::Battery,
            Run::Paused => Power::Low,
            Run::Covered(p) => p,
        }
    }
    /// The one transition table.
    fn next(self, e: Event) -> Run {
        match (self, e) {
            (Run::Covered(_), Event::PowerIs(p)) => Run::Covered(p),
            (_, Event::PowerIs(p)) => Run::on_power(p),
            (Run::Covered(p), Event::FrameShown) => Run::on_power(p),
            (s, Event::FrameShown) => s,
            // Paused commits nothing, so a missing callback tells nothing
            (Run::Paused, Event::FrameLate) => Run::Paused,
            (s, Event::FrameLate) => Run::Covered(s.power()),
        }
    }
    /// Time between simulation steps; None = do not step.
    fn interval(self, cfg: &Config) -> Option<Duration> {
        match self {
            Run::Running => Some(Duration::from_secs_f64(1.0 / cfg.fps)),
            Run::Throttled => Some(Duration::from_secs_f64(1.0 / cfg.battery_fps)),
            Run::Paused | Run::Covered(_) => None,
        }
    }
}

struct Config {
    seed: String,
    biome: Option<String>,
    cell: u32,
    fps: f64,
    battery_fps: f64,
    pause_below: u32,
    stats: bool,
}

fn config() -> Config {
    let mut c = Config { seed: "alchemy".into(), biome: None, cell: 3, fps: 20.0, battery_fps: 8.0, pause_below: 15, stats: false };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let bad = || -> ! {
        eprintln!("usage: noitaworld-wallpaper [--seed S] [--biome KEY] [--cell N] [--fps N] [--battery-fps N] [--pause-below PCT] [--stats]");
        std::process::exit(2)
    };
    let mut it = args.iter();
    while let Some(k) = it.next() {
        if k == "--stats" {
            c.stats = true;
            continue;
        }
        let v = it.next().unwrap_or_else(|| bad());
        let num = || v.parse::<f64>().ok().filter(|n| *n > 0.0).unwrap_or_else(|| bad());
        match k.as_str() {
            "--seed" => c.seed = v.clone(),
            "--biome" => c.biome = Some(v.clone()),
            "--cell" => c.cell = num() as u32,
            "--fps" => c.fps = num(),
            "--battery-fps" => c.battery_fps = num(),
            "--pause-below" => c.pause_below = num() as u32,
            _ => bad(),
        }
    }
    if let Some(b) = &c.biome {
        if !noitaworld::BIOMES.iter().any(|x| x.key == b) {
            eprintln!("unknown biome '{b}'");
            std::process::exit(2);
        }
    }
    c
}

/// Mains if any mains supply is online (or there is no battery at all); else Battery or Low by charge.
fn read_power(pause_below: u32) -> Power {
    let Ok(dir) = std::fs::read_dir("/sys/class/power_supply") else { return Power::Mains };
    let (mut mains, mut battery) = (false, None::<u32>);
    for e in dir.flatten() {
        let read = |f: &str| std::fs::read_to_string(e.path().join(f)).unwrap_or_default().trim().to_string();
        match read("type").as_str() {
            "Mains" => mains |= read("online") == "1",
            "Battery" => battery = read("capacity").parse().ok().or(battery),
            _ => {}
        }
    }
    match battery {
        _ if mains => Power::Mains,
        None => Power::Mains,
        Some(c) if c < pause_below => Power::Low,
        Some(_) => Power::Battery,
    }
}

/// One wl_shm buffer and the world pixels it currently holds (0 = unknown: world pixels are opaque).
struct Frame {
    buffer: Buffer,
    shown: Vec<u32>,
}

/// How a surface's pictures reach the compositor, picked when it is sized.
enum Paint {
    /// the grid as a GL texture, scaled up on the GPU the compositor uses (see gl.rs)
    Gl(gl::GlSurface),
    /// every cell drawn `cell` x `cell` pixels into wl_shm buffers on the CPU (when GL is not available); the
    /// compositor then uploads the damaged part of a full-size buffer each frame, which costs it far more
    Shm { pool: SlotPool, frames: Vec<Frame> },
}

struct Screen {
    output: wl_output::WlOutput,
    layer: LayerSurface,
    run: Run,
    /// surface size in logical pixels
    logical: (u32, u32),
    world: Option<World>,
    paint: Option<Paint>,
    last_step: Instant,
    /// when the outstanding frame callback was requested
    waiting_since: Option<Instant>,
    /// frames shown and time spent stepping since the last --stats report
    shown: u32,
    stepping: Duration,
}

impl Screen {
    fn ready(&self) -> bool {
        self.world.is_some()
    }

    /// Give back the GL surface, if any.
    fn release(&mut self, gl: Option<&gl::Gl>) {
        if let (Some(Paint::Gl(s)), Some(g)) = (self.paint.take(), gl) {
            g.destroy(s);
        }
    }

    /// Size the world and the way it is painted for the configured surface.
    fn build(&mut self, cfg: &Config, shm: &Shm, gl: Option<&gl::Gl>) {
        self.release(gl);
        let (w, h) = self.logical;
        let cell = cfg.cell.max(1);
        let (gw, gh) = (w.div_ceil(cell) as usize, h.div_ceil(cell) as usize);
        let t0 = Instant::now();
        self.world = Some(World::new(gw, gh, seed(&cfg.seed), cfg.biome.as_deref(), 40));
        let surface = self.layer.wl_surface();
        let gl_paint = gl.and_then(|g| {
            g.surface(surface, (w as i32, h as i32), (gw as i32, gh as i32), cell as i32)
                .map_err(|e| eprintln!("noitaworld: GL surface failed ({e}), painting on the CPU"))
                .ok()
        });
        self.paint = Some(match gl_paint {
            Some(s) => Paint::Gl(s),
            None => {
                let mut pool = SlotPool::new((w * h * 4 * 2) as usize, shm).expect("wl_shm pool");
                let frames = (0..2)
                    .map(|_| {
                        let (buffer, _) =
                            pool.create_buffer(w as i32, h as i32, w as i32 * 4, wl_shm::Format::Xrgb8888).expect("buffer");
                        Frame { buffer, shown: vec![0; gw * gh] }
                    })
                    .collect();
                Paint::Shm { pool, frames }
            }
        });
        let b = self.world.as_ref().map(|w| w.biome().name).unwrap_or_default();
        let how = if matches!(self.paint, Some(Paint::Gl(_))) { "GL" } else { "shm" };
        eprintln!("noitaworld: {w}x{h} px, {gw}x{gh} cells, seed {}, {b}, {how}, made in {:?}", cfg.seed, t0.elapsed());
    }

    /// Show the world: ask for a frame callback and commit the new picture.
    fn present(&mut self, qh: &QueueHandle<App>, cell: u32, gl: Option<&gl::Gl>) {
        let (Some(world), Some(paint)) = (self.world.as_ref(), self.paint.as_mut()) else { return };
        let surface = self.layer.wl_surface();
        match paint {
            Paint::Gl(s) => {
                let Some(g) = gl else { return };
                surface.frame(qh, surface.clone());
                if let Err(e) = g.present(s, world.buf()) {
                    eprintln!("noitaworld: {e}");
                    return;
                }
            }
            Paint::Shm { pool, frames } => {
                let Some(frame) = frames.iter_mut().find(|f| f.buffer.canvas(pool).is_some()) else { return };
                let canvas = frame.buffer.canvas(pool).expect("free buffer");
                let (w, h) = (self.logical.0 as usize, self.logical.1 as usize);
                let cell = cell.max(1) as usize;
                let (gw, src) = (world.w, world.buf());
                // rewrite changed cells; damage whole 16x16-cell chunks merged into runs per chunk row, so the
                // compositor uploads a few dozen rectangles instead of one per changed run of cells
                let cw = gw.div_ceil(16);
                let mut dirty = vec![false; cw * (src.len() / gw).div_ceil(16)];
                for (gy, row) in src.chunks_exact(gw).enumerate() {
                    let shown = &mut frame.shown[gy * gw..(gy + 1) * gw];
                    for gx in 0..gw {
                        if row[gx] == shown[gx] {
                            continue;
                        }
                        let c = row[gx]; // ABGR -> XRGB
                        let px = (0xff00_0000 | (c & 0xff) << 16 | (c & 0xff00) | (c >> 16 & 0xff)).to_le_bytes();
                        let (x0, x1) = (gx * cell, ((gx + 1) * cell).min(w));
                        for y in gy * cell..((gy + 1) * cell).min(h) {
                            for p in canvas[(y * w + x0) * 4..(y * w + x1) * 4].chunks_exact_mut(4) {
                                p.copy_from_slice(&px);
                            }
                        }
                        shown[gx] = c;
                        dirty[gy / 16 * cw + gx / 16] = true;
                    }
                }
                let span = (16 * cell) as i32;
                for (cy, row) in dirty.chunks_exact(cw).enumerate() {
                    let mut cx = 0;
                    while cx < cw {
                        let start = cx;
                        while cx < cw && row[cx] {
                            cx += 1;
                        }
                        if cx > start {
                            surface.damage_buffer(start as i32 * span, cy as i32 * span, (cx - start) as i32 * span, span);
                        }
                        cx += 1;
                    }
                }
                surface.frame(qh, surface.clone());
                frame.buffer.attach_to(surface).expect("attach");
                self.layer.commit();
            }
        }
        self.waiting_since = Some(Instant::now());
    }

    fn event(&mut self, e: Event) {
        let next = self.run.next(e);
        if next != self.run {
            eprintln!("noitaworld: {} {:?} -> {next:?}", self.output.id(), self.run);
            self.run = next;
        }
    }
}

struct App {
    cfg: Config,
    registry: RegistryState,
    outputs: OutputState,
    compositor: CompositorState,
    layer_shell: LayerShell,
    shm: Shm,
    /// None: no usable EGL, surfaces paint on the CPU
    gl: Option<gl::Gl>,
    screens: Vec<Screen>,
    power: Power,
    power_read: Instant,
    stats_at: Instant,
}

impl App {
    fn screen(&mut self, surface: &wl_surface::WlSurface) -> Option<&mut Screen> {
        self.screens.iter_mut().find(|s| s.layer.wl_surface() == surface)
    }

    /// Advance every screen that is due; return how long the loop may sleep.
    fn tick(&mut self, qh: &QueueHandle<App>) -> Duration {
        let now = Instant::now();
        if now >= self.power_read {
            self.power = read_power(self.cfg.pause_below);
            self.power_read = now + POWER_POLL;
            for s in &mut self.screens {
                s.event(Event::PowerIs(self.power));
            }
        }
        if self.cfg.stats && now >= self.stats_at {
            let secs = (now - self.stats_at + STATS_EVERY).as_secs_f64();
            for s in &mut self.screens {
                let step = s.stepping.as_secs_f64() * 1e3 / s.shown.max(1) as f64;
                eprintln!("noitaworld: {} {:?} {:.1} fps, step {step:.2} ms", s.output.id(), s.run, s.shown as f64 / secs);
                (s.shown, s.stepping) = (0, Duration::ZERO);
            }
            self.stats_at = now + STATS_EVERY;
        }
        let mut sleep = self.power_read.min(if self.cfg.stats { self.stats_at } else { self.power_read }) - now;
        for s in self.screens.iter_mut().filter(|s| s.ready()) {
            if let Some(t) = s.waiting_since {
                // one frame in flight at a time; its callback wakes the loop when it comes
                match LATE.checked_sub(now - t) {
                    Some(left) if !left.is_zero() => sleep = sleep.min(left),
                    _ => s.event(Event::FrameLate),
                }
                continue;
            }
            let Some(iv) = s.run.interval(&self.cfg) else { continue };
            let due = s.last_step + iv;
            if now >= due {
                s.last_step = if now - due > iv { now } else { due };
                if let Some(w) = s.world.as_mut() {
                    let t = Instant::now();
                    w.step();
                    s.stepping += t.elapsed();
                }
                s.present(qh, self.cfg.cell, self.gl.as_ref());
                sleep = sleep.min(iv);
            } else {
                sleep = sleep.min(due - now);
            }
        }
        sleep
    }
}

impl CompositorHandler for App {
    // buffers are sized in logical pixels (scale 1); a HiDPI output scales them up
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, surface: &wl_surface::WlSurface, _: u32) {
        if let Some(s) = self.screen(surface) {
            s.waiting_since = None;
            s.shown += 1;
            s.event(Event::FrameShown);
        }
    }
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}

impl OutputHandler for App {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }
    fn new_output(&mut self, _: &Connection, qh: &QueueHandle<Self>, output: wl_output::WlOutput) {
        let surface = self.compositor.create_surface(qh);
        let layer = self.layer_shell.create_layer_surface(qh, surface, Layer::Background, Some("noitaworld"), Some(&output));
        layer.set_anchor(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        layer.set_size(0, 0);
        layer.commit();
        self.screens.push(Screen {
            output,
            layer,
            run: Run::on_power(self.power),
            logical: (0, 0),
            world: None,
            paint: None,
            last_step: Instant::now(),
            waiting_since: None,
            shown: 0,
            stepping: Duration::ZERO,
        });
    }
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, output: wl_output::WlOutput) {
        let gl = self.gl.as_ref();
        self.screens.retain_mut(|s| {
            let keep = s.output != output;
            if !keep {
                s.release(gl);
            }
            keep
        });
    }
}

impl LayerShellHandler for App {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        let gl = self.gl.as_ref();
        self.screens.retain_mut(|s| {
            let keep = &s.layer != layer;
            if !keep {
                s.release(gl);
            }
            keep
        });
    }
    fn configure(&mut self, _: &Connection, qh: &QueueHandle<Self>, layer: &LayerSurface, c: LayerSurfaceConfigure, _: u32) {
        let (cfg, shm, gl) = (&self.cfg, &self.shm, self.gl.as_ref());
        let Some(s) = self.screens.iter_mut().find(|s| &s.layer == layer) else { return };
        let logical = (c.new_size.0.max(1), c.new_size.1.max(1));
        if logical != s.logical || !s.ready() {
            s.logical = logical;
            s.build(cfg, shm, gl);
            s.present(qh, cfg.cell, gl); // the first picture at once, whatever the state
        }
    }
}

impl ShmHandler for App {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for App {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState];
}

delegate_compositor!(App);
delegate_output!(App);
delegate_shm!(App);
delegate_layer!(App);
delegate_registry!(App);

fn main() {
    let cfg = config();
    let conn = Connection::connect_to_env().unwrap_or_else(|e| {
        eprintln!("noitaworld: no Wayland display: {e}");
        std::process::exit(1)
    });
    let (globals, queue) = registry_queue_init(&conn).expect("registry");
    let qh = queue.handle();
    let power = read_power(cfg.pause_below);
    let mut app = App {
        registry: RegistryState::new(&globals),
        outputs: OutputState::new(&globals, &qh),
        compositor: CompositorState::bind(&globals, &qh).expect("wl_compositor"),
        layer_shell: LayerShell::bind(&globals, &qh).expect("wlr-layer-shell (the compositor must support it)"),
        shm: Shm::bind(&globals, &qh).expect("wl_shm"),
        gl: gl::Gl::new(conn.backend().display_ptr().cast())
            .map_err(|e| eprintln!("noitaworld: no GL ({e}), painting on the CPU"))
            .ok(),
        screens: Vec::new(),
        power,
        power_read: Instant::now() + POWER_POLL,
        stats_at: Instant::now() + STATS_EVERY,
        cfg,
    };
    let mut ev: EventLoop<App> = EventLoop::try_new().expect("event loop");
    WaylandSource::new(conn, queue).insert(ev.handle()).expect("wayland source");
    loop {
        let sleep = app.tick(&qh);
        ev.dispatch(Some(sleep), &mut app).expect("dispatch");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transitions() {
        use Event::*;
        assert_eq!(Run::Running.next(PowerIs(Power::Battery)), Run::Throttled);
        assert_eq!(Run::Throttled.next(PowerIs(Power::Low)), Run::Paused);
        assert_eq!(Run::Paused.next(PowerIs(Power::Mains)), Run::Running);
        assert_eq!(Run::Running.next(FrameLate), Run::Covered(Power::Mains));
        assert_eq!(Run::Throttled.next(FrameLate), Run::Covered(Power::Battery));
        assert_eq!(Run::Paused.next(FrameLate), Run::Paused);
        assert_eq!(Run::Covered(Power::Mains).next(PowerIs(Power::Battery)), Run::Covered(Power::Battery));
        assert_eq!(Run::Covered(Power::Battery).next(FrameShown), Run::Throttled);
        assert_eq!(Run::Running.next(FrameShown), Run::Running);
    }
}
