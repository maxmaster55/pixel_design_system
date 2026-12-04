//! The GL presenter: the world grid goes to the compositor's GPU as one small texture per step (640x360 for a
//! 1080p output at cell 3) and is drawn with nearest sampling, so the pixels stay hard-edged and the compositor
//! gets a GPU buffer instead of uploading a full-screen shared-memory one each frame.
//! EGL, GLES and libwayland-egl are dlopen()ed; only Mesa's EGL vendor is used (see `prefer_mesa`).
use glow::HasContext;
use khronos_egl as egl;
use smithay_client_toolkit::reexports::client::{protocol::wl_surface::WlSurface, Proxy};
use std::ffi::c_void;
use wayland_egl::WlEglSurface;

/// EGL_PLATFORM_WAYLAND_KHR (EGL_KHR_platform_wayland)
const PLATFORM_WAYLAND: egl::Enum = 0x31D8;

const VERTEX: &str = "attribute vec2 p; uniform vec2 s; varying vec2 uv;
void main() { uv = vec2(p.x + 1.0, 1.0 - p.y) * 0.5 * s; gl_Position = vec4(p, 0.0, 1.0); }";
const FRAGMENT: &str = "precision mediump float; varying vec2 uv; uniform sampler2D t;
void main() { gl_FragColor = vec4(texture2D(t, uv).rgb, 1.0); }";

pub struct Gl {
    egl: egl::DynamicInstance<egl::EGL1_5>,
    display: egl::Display,
    config: egl::Config,
    context: egl::Context,
    gl: glow::Context,
    program: glow::Program,
    scale: Option<glow::UniformLocation>,
    quad: glow::Buffer,
}

/// One output's EGL window surface and the texture holding its world grid.
pub struct GlSurface {
    _wl: WlEglSurface,
    surface: egl::Surface,
    texture: glow::Texture,
    grid: (i32, i32),
    size: (i32, i32),
    /// the part of the texture shown (the last cell row/column may be cut)
    shown: (f32, f32),
}

/// Point glvnd at Mesa's EGL vendor only (unless the caller chose one), so EGL runs on the GPU the compositor
/// uses and never loads the NVIDIA vendor, which would wake a discrete GPU. Call before any EGL is loaded.
fn prefer_mesa() {
    const VAR: &str = "__EGL_VENDOR_LIBRARY_FILENAMES";
    if std::env::var_os(VAR).is_some() {
        return;
    }
    let dirs = ["/run/opengl-driver/share/glvnd/egl_vendor.d", "/usr/share/glvnd/egl_vendor.d", "/etc/glvnd/egl_vendor.d"];
    let mesa = dirs.iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().map(|e| e.path()).find(|p| {
        p.extension().is_some_and(|x| x == "json") && p.file_name().is_some_and(|n| n.to_string_lossy().contains("mesa"))
    });
    if let Some(m) = mesa {
        // single-threaded here: nothing else reads the environment yet
        std::env::set_var(VAR, m);
    }
}

fn err(what: &str) -> impl Fn(egl::Error) -> String + '_ {
    move |e| format!("{what}: {e}")
}

impl Gl {
    /// GLES 2 on the Wayland connection's display (`display` = its wl_display pointer).
    pub fn new(display: *mut c_void) -> Result<Gl, String> {
        prefer_mesa();
        // SAFETY: loads libEGL.so.1 through libloading; its symbols are checked against EGL 1.5
        let egl = unsafe { egl::DynamicInstance::<egl::EGL1_5>::load_required() }.map_err(|e| format!("libEGL: {e}"))?;
        // SAFETY: `display` is the live wl_display of this process's connection
        let display = unsafe { egl.get_platform_display(PLATFORM_WAYLAND, display, &[egl::ATTRIB_NONE]) }.map_err(err("display"))?;
        egl.initialize(display).map_err(err("initialize"))?;
        egl.bind_api(egl::OPENGL_ES_API).map_err(err("bind GLES"))?;
        let attrs = [
            egl::RED_SIZE, 8, egl::GREEN_SIZE, 8, egl::BLUE_SIZE, 8,
            egl::SURFACE_TYPE, egl::WINDOW_BIT, egl::RENDERABLE_TYPE, egl::OPENGL_ES2_BIT, egl::NONE,
        ];
        let config = egl.choose_first_config(display, &attrs).map_err(err("config"))?.ok_or("no EGL config")?;
        let context =
            egl.create_context(display, config, None, &[egl::CONTEXT_CLIENT_VERSION, 2, egl::NONE]).map_err(err("context"))?;
        egl.make_current(display, None, None, Some(context)).map_err(err("make current"))?;
        // SAFETY: the context is current; the loader returns GLES entry points of that context
        let gl = unsafe {
            glow::Context::from_loader_function(|s| egl.get_proc_address(s).map_or(std::ptr::null(), |f| f as *const c_void))
        };
        // SAFETY: plain GLES 2 calls on the current context
        let (program, scale, quad) = unsafe {
            let program = gl.create_program()?;
            for (kind, src) in [(glow::VERTEX_SHADER, VERTEX), (glow::FRAGMENT_SHADER, FRAGMENT)] {
                let sh = gl.create_shader(kind)?;
                gl.shader_source(sh, src);
                gl.compile_shader(sh);
                if !gl.get_shader_compile_status(sh) {
                    return Err(gl.get_shader_info_log(sh));
                }
                gl.attach_shader(program, sh);
            }
            gl.bind_attrib_location(program, 0, "p");
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                return Err(gl.get_program_info_log(program));
            }
            let quad = gl.create_buffer()?;
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(quad));
            let corners: Vec<u8> = [-1f32, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0].iter().flat_map(|v| v.to_ne_bytes()).collect();
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &corners, glow::STATIC_DRAW);
            (program, gl.get_uniform_location(program, "s"), quad)
        };
        // SAFETY: as above
        let renderer = unsafe { gl.get_parameter_string(glow::RENDERER) };
        eprintln!("noitaworld: GL on {renderer}");
        Ok(Gl { egl, display, config, context, gl, program, scale, quad })
    }

    /// A window surface of `size` pixels showing a `grid` of cells, `cell` pixels each.
    pub fn surface(&self, wl: &WlSurface, size: (i32, i32), grid: (i32, i32), cell: i32) -> Result<GlSurface, String> {
        let wl_egl = WlEglSurface::new(wl.id(), size.0, size.1).map_err(|e| format!("wl_egl_window: {e}"))?;
        // SAFETY: wl_egl lives in the returned GlSurface as long as the EGL surface
        let surface = unsafe {
            self.egl.create_window_surface(self.display, self.config, wl_egl.ptr() as egl::NativeWindowType, None)
        }
        .map_err(err("window surface"))?;
        self.egl.make_current(self.display, Some(surface), Some(surface), Some(self.context)).map_err(err("make current"))?;
        // frames are paced by our own frame callbacks; swapping must never block on them
        self.egl.swap_interval(self.display, 0).map_err(err("swap interval"))?;
        // SAFETY: GLES 2 calls on the current context; the texture is sized before any upload
        let texture = unsafe {
            let t = self.gl.create_texture()?;
            self.gl.bind_texture(glow::TEXTURE_2D, Some(t));
            for (k, v) in [
                (glow::TEXTURE_MIN_FILTER, glow::NEAREST),
                (glow::TEXTURE_MAG_FILTER, glow::NEAREST),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                self.gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
            }
            self.gl.tex_image_2d(
                glow::TEXTURE_2D, 0, glow::RGBA as i32, grid.0, grid.1, 0, glow::RGBA, glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(None),
            );
            t
        };
        let shown = (size.0 as f32 / cell as f32 / grid.0 as f32, size.1 as f32 / cell as f32 / grid.1 as f32);
        Ok(GlSurface { _wl: wl_egl, surface, texture, grid, size, shown })
    }

    /// Upload the world (ABGR words = RGBA bytes) and swap, which commits the surface.
    pub fn present(&self, s: &GlSurface, pixels: &[u32]) -> Result<(), String> {
        self.egl.make_current(self.display, Some(s.surface), Some(s.surface), Some(self.context)).map_err(err("make current"))?;
        // SAFETY: u32 -> u8 view of the same memory; GLES 2 calls on the current context
        unsafe {
            let bytes = std::slice::from_raw_parts(pixels.as_ptr().cast::<u8>(), pixels.len() * 4);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(s.texture));
            self.gl.tex_sub_image_2d(
                glow::TEXTURE_2D, 0, 0, 0, s.grid.0, s.grid.1, glow::RGBA, glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(bytes)),
            );
            self.gl.viewport(0, 0, s.size.0, s.size.1);
            self.gl.use_program(Some(self.program));
            self.gl.uniform_2_f32(self.scale.as_ref(), s.shown.0, s.shown.1);
            self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.quad));
            self.gl.enable_vertex_attrib_array(0);
            self.gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);
            self.gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        }
        self.egl.swap_buffers(self.display, s.surface).map_err(err("swap"))
    }

    pub fn destroy(&self, s: GlSurface) {
        // SAFETY: the texture belongs to this context; the surface is not used again
        unsafe { self.gl.delete_texture(s.texture) };
        let _ = self.egl.make_current(self.display, None, None, Some(self.context));
        let _ = self.egl.destroy_surface(self.display, s.surface);
    }
}
