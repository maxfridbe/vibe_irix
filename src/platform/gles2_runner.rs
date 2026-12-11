//! Native OpenGL ES 2.0 runner for Android (specifically Mali-400 / GLES 2.0 hardware).
use android_activity::{
    AndroidApp, InputStatus, MainEvent, PollEvent,
    input::{InputEvent, MotionAction},
};
use bevy_egui::egui;
use glow::HasContext;
use khronos_egl as egl;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

unsafe extern "C" {
    fn __android_log_print(
        prio: i32,
        tag: *const std::os::raw::c_char,
        fmt: *const std::os::raw::c_char,
        ...
    ) -> i32;
    fn dlopen(
        filename: *const std::os::raw::c_char,
        flag: std::os::raw::c_int,
    ) -> *mut std::ffi::c_void;
    fn dlsym(
        handle: *mut std::ffi::c_void,
        symbol: *const std::os::raw::c_char,
    ) -> *mut std::ffi::c_void;
}

macro_rules! alog {
    ($($arg:tt)*) => {{
        let msg = std::ffi::CString::new(format!($($arg)*)).unwrap_or_default();
        let tag = std::ffi::CString::new("VibeGLES2").unwrap();
        let fmt = std::ffi::CString::new("%s").unwrap();
        unsafe {
            __android_log_print(4, tag.as_ptr(), fmt.as_ptr(), msg.as_ptr());
        }
    }};
}

struct AndroidLogger;
impl ::log::Log for AndroidLogger {
    fn enabled(&self, _metadata: &::log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &::log::Record) {
        alog!("[{}] {}", record.target(), record.args());
    }
    fn flush(&self) {}
}
static LOGGER: AndroidLogger = AndroidLogger;

pub fn run() {
    let _ = ::log::set_logger(&LOGGER);
    ::log::set_max_level(::log::LevelFilter::Debug);
    alog!("Starting Vibe IRIX GLES2 native runner");

    let app: AndroidApp = match super::android::activity() {
        Some(a) => a,
        None => {
            alog!("AndroidApp handle is missing");
            return;
        }
    };

    // Load EGL dynamically from system libEGL.so
    let egl = unsafe {
        match egl::DynamicInstance::<egl::EGL1_4>::load_required() {
            Ok(e) => Arc::new(e),
            Err(err) => {
                alog!("Failed to load EGL: {err:?}");
                return;
            }
        }
    };

    let display = match unsafe { egl.get_display(egl::DEFAULT_DISPLAY) } {
        Some(d) => d,
        None => {
            alog!("eglGetDisplay returned None");
            return;
        }
    };

    if let Err(err) = egl.initialize(display) {
        alog!("eglInitialize failed: {err:?}");
        return;
    }
    alog!("EGL initialized successfully");

    let config_attribs = [
        egl::RENDERABLE_TYPE,
        egl::OPENGL_ES2_BIT,
        egl::SURFACE_TYPE,
        egl::WINDOW_BIT,
        egl::RED_SIZE,
        8,
        egl::GREEN_SIZE,
        8,
        egl::BLUE_SIZE,
        8,
        egl::ALPHA_SIZE,
        8,
        egl::DEPTH_SIZE,
        16,
        egl::NONE,
    ];

    let config = match egl.choose_first_config(display, &config_attribs) {
        Ok(Some(c)) => c,
        _ => {
            alog!("No suitable EGL config found");
            return;
        }
    };
    alog!("EGL config chosen");

    let context_attribs = [egl::CONTEXT_CLIENT_VERSION, 2, egl::NONE];

    let egl_context = match egl.create_context(display, config, None, &context_attribs) {
        Ok(c) => c,
        Err(err) => {
            alog!("eglCreateContext failed: {err:?}");
            return;
        }
    };
    alog!("EGL context created");

    // Open system libGLESv2.so for core OpenGL ES symbols
    let gles2_lib = unsafe { dlopen(b"libGLESv2.so\0".as_ptr() as _, 2) }; // RTLD_NOW = 2
    alog!("libGLESv2.so dlopen handle: {gles2_lib:?}");

    let egui_ctx = egui::Context::default();
    egui_ctx.tessellation_options_mut(|opts| {
        opts.feathering = false; // Disable expensive software AA geometry generation on Cortex-A7
    });
    crate::fonts::install(&egui_ctx, crate::fonts::DesktopFont::Sans);

    let mut shell = crate::shell::Shell::default();
    let mut contacts = crate::input::ContactInput::default();
    let mut keyboard_pending = Vec::new();
    let start_time = Instant::now();

    let mut surface: Option<egl::Surface> = None;
    let mut gl: Option<Arc<glow::Context>> = None;
    let mut painter: Option<egui_glow::Painter> = None;
    let mut width = 1280;
    let mut height = 800;
    let mut raw_input = egui::RawInput::default();
    raw_input.screen_rect = Some(egui::Rect::from_min_size(
        egui::pos2(0.0, 0.0),
        egui::vec2(width as f32, height as f32),
    ));

    let mut frame_count: u64 = 0;
    let mut redraw_needed = true;
    let mut repaint_delay = Duration::ZERO;

    loop {
        let t0 = Instant::now();
        let timeout = if redraw_needed && surface.is_some() {
            Some(Duration::ZERO)
        } else {
            Some(repaint_delay.clamp(Duration::from_millis(16), Duration::from_millis(250)))
        };

        let mut destroyed = false;
        app.poll_events(timeout, |poll_event| match poll_event {
            PollEvent::Main(main_event) => match main_event {
                MainEvent::InitWindow { .. } | MainEvent::Resume { .. } => {
                    if let Some(native_window) = app.native_window() {
                        width = native_window.width();
                        height = native_window.height();
                        alog!("InitWindow/Resume: size {}x{}", width, height);

                        if surface.is_none() {
                            let window_ptr = native_window.ptr().as_ptr() as *mut std::ffi::c_void;
                            match unsafe {
                                egl.create_window_surface(display, config, window_ptr, None)
                            } {
                                Ok(s) => {
                                    if egl
                                        .make_current(display, Some(s), Some(s), Some(egl_context))
                                        .is_ok()
                                    {
                                        surface = Some(s);
                                        alog!("Window surface created and made current");
                                        if gl.is_none() {
                                            let egl_clone = egl.clone();
                                            let glow_ctx = Arc::new(unsafe {
                                                glow::Context::from_loader_function(move |name| {
                                                    let proc = egl_clone.get_proc_address(name);
                                                    if let Some(p) = proc {
                                                        return p as *const _;
                                                    }
                                                    if !gles2_lib.is_null() {
                                                        let c_name =
                                                            std::ffi::CString::new(name).unwrap();
                                                        let sym = dlsym(gles2_lib, c_name.as_ptr());
                                                        if !sym.is_null() {
                                                            return sym as *const _;
                                                        }
                                                    }
                                                    std::ptr::null()
                                                })
                                            });
                                            alog!("GL Version: {:?}", unsafe {
                                                glow_ctx.get_parameter_string(glow::VERSION)
                                            });
                                            alog!("GL Renderer: {:?}", unsafe {
                                                glow_ctx.get_parameter_string(glow::RENDERER)
                                            });
                                            alog!("GL Shading Language: {:?}", unsafe {
                                                glow_ctx.get_parameter_string(
                                                    glow::SHADING_LANGUAGE_VERSION,
                                                )
                                            });

                                            match egui_glow::Painter::new(
                                                glow_ctx.clone(),
                                                "",
                                                Some(egui_glow::ShaderVersion::Es100),
                                                false,
                                            ) {
                                                Ok(p) => {
                                                    alog!(
                                                        "egui_glow Painter initialized with Es100!"
                                                    );
                                                    painter = Some(p);
                                                    gl = Some(glow_ctx);
                                                }
                                                Err(err) => {
                                                    alog!("Painter::new error: {err:?}");
                                                }
                                            }
                                        }
                                    }
                                }
                                Err(err) => {
                                    alog!("create_window_surface error: {err:?}");
                                }
                            }
                        }
                        redraw_needed = true;
                    }
                }
                MainEvent::TerminateWindow { .. } | MainEvent::Pause => {
                    alog!("TerminateWindow / Pause");
                    if let Some(s) = surface.take() {
                        let _ = egl.make_current(display, None, None, None);
                        let _ = egl.destroy_surface(display, s);
                    }
                }
                MainEvent::WindowResized { .. } => {
                    if let Some(native_window) = app.native_window() {
                        width = native_window.width();
                        height = native_window.height();
                        alog!("WindowResized to {}x{}", width, height);
                        redraw_needed = true;
                    }
                }
                MainEvent::RedrawNeeded { .. } => {
                    redraw_needed = true;
                }
                MainEvent::Destroy => destroyed = true,
                MainEvent::InputAvailable => {
                    redraw_needed = true;
                }
                _ => {}
            },
            _ => {}
        });

        if destroyed {
            let _ = egl.make_current(display, None, None, None);
            if let Some(s) = surface.take() {
                let _ = egl.destroy_surface(display, s);
            }
            let _ = egl.destroy_context(display, egl_context);
            let _ = egl.terminate(display);
            return;
        }

        // Drain Android input events
        if let Ok(mut input_iter) = app.input_events_iter() {
            let pps = egui_ctx.pixels_per_point();
            while input_iter.next(|event| {
                if let InputEvent::MotionEvent(motion) = event {
                    let action = motion.action();
                    if let Some(pointer) = motion.pointers().next() {
                        let pos = egui::pos2(pointer.x() / pps, pointer.y() / pps);
                        match action {
                            MotionAction::Down => {
                                raw_input.events.push(egui::Event::PointerMoved(pos));
                                raw_input.events.push(egui::Event::PointerButton {
                                    pos,
                                    button: egui::PointerButton::Primary,
                                    pressed: true,
                                    modifiers: egui::Modifiers::default(),
                                });
                                redraw_needed = true;
                                repaint_delay = Duration::ZERO;
                            }
                            MotionAction::Move => {
                                raw_input.events.push(egui::Event::PointerMoved(pos));
                                redraw_needed = true;
                                repaint_delay = Duration::ZERO;
                            }
                            MotionAction::Up => {
                                raw_input.events.push(egui::Event::PointerMoved(pos));
                                raw_input.events.push(egui::Event::PointerButton {
                                    pos,
                                    button: egui::PointerButton::Primary,
                                    pressed: false,
                                    modifiers: egui::Modifiers::default(),
                                });
                                redraw_needed = true;
                                repaint_delay = Duration::ZERO;
                            }
                            _ => {}
                        }
                    }
                    InputStatus::Handled
                } else {
                    InputStatus::Unhandled
                }
            }) {}
        }

        // Poll Android IME / soft keyboard events
        let kb_events = super::keyboard::poll_events(&mut keyboard_pending);
        if !kb_events.is_empty() {
            raw_input.events.extend(kb_events);
            redraw_needed = true;
        }

        let t_poll = t0.elapsed();

        if let (Some(surf), Some(glow_ctx), Some(p)) = (surface, &gl, &mut painter) {
            let elapsed = start_time.elapsed().as_secs_f64();
            egui_ctx.set_zoom_factor(shell.desktop.ui_scale);
            let pps = egui_ctx.pixels_per_point();

            let mut input = raw_input.take();
            input.screen_rect = Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(width as f32 / pps, height as f32 / pps),
            ));
            contacts.prepare(&mut input, &egui_ctx, shell.desktop.large_controls);

            let t_egui_start = Instant::now();
            let full_output = egui_ctx.run(input, |ctx| {
                shell.show_host(ctx, elapsed);
            });
            let t_egui = t_egui_start.elapsed();

            // Drain synthetic events from the in-app on-screen keyboard into the next frame.
            let osk_events = shell.take_osk_events();
            if !osk_events.is_empty() {
                raw_input.events.extend(osk_events);
                redraw_needed = true;
                repaint_delay = Duration::ZERO;
            }

            let t_tess_start = Instant::now();
            let clipped_primitives = egui_ctx.tessellate(full_output.shapes, pps);
            let t_tess = t_tess_start.elapsed();

            unsafe {
                glow_ctx.viewport(0, 0, width, height);
                glow_ctx.clear_color(0.3, 0.43, 0.58, 1.0);
                glow_ctx.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            }

            let t_paint_start = Instant::now();
            p.paint_and_update_textures(
                [width as u32, height as u32],
                pps,
                &clipped_primitives,
                &full_output.textures_delta,
            );
            let t_paint = t_paint_start.elapsed();

            let t_swap_start = Instant::now();
            if let Err(err) = egl.swap_buffers(display, surf) {
                alog!("eglSwapBuffers error: {err:?}");
            }
            let t_swap = t_swap_start.elapsed();

            frame_count += 1;
            if frame_count <= 5 || frame_count % 30 == 0 {
                let gl_err = unsafe { glow_ctx.get_error() };
                alog!(
                    "Frame #{}: total={:?} (poll={:?}, egui={:?}, tess={:?}, paint={:?}, swap={:?}), prims={}, gl_err={:#x}",
                    frame_count,
                    t0.elapsed(),
                    t_poll,
                    t_egui,
                    t_tess,
                    t_paint,
                    t_swap,
                    clipped_primitives.len(),
                    gl_err,
                );
            }

            let min_delay = full_output
                .viewport_output
                .values()
                .map(|v| v.repaint_delay)
                .min()
                .unwrap_or(Duration::MAX);
            repaint_delay = min_delay;
            redraw_needed =
                min_delay <= Duration::from_millis(16) || !full_output.textures_delta.is_empty();
        }
    }
}
