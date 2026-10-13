/// Application: owns the window, GPU, renderers, and main loop.
///
/// This is the top-level orchestrator. It creates everything,
/// handles events, runs the simulation, and renders frames.

use crate::cloth::Simulation;
use crate::pattern::Pattern;
use crate::render::{Camera3D, ClothRenderer, PatternRenderer};
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

/// Which view to show in the main viewport.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Pattern2D,
    Cloth3D,
}

/// Application state — everything needed to run one frame.
pub struct AppState {
    pub pattern: Pattern,
    pub simulation: Simulation,
    pub camera: Camera3D,
    pub view_mode: ViewMode,
    pub simulating: bool,
    pub pattern_scale: f32,
    pub pattern_pan: [f32; 2],
    pub fps: f64,
    // Internal tracking
    last_frame: Instant,
    frame_count: u32,
    fps_timer: Instant,
    // Mouse state for camera control
    mouse_dragging: bool,
    last_mouse_pos: Option<winit::dpi::PhysicalPosition<f64>>,
}

/// Application: window + GPU + renderers.
pub struct App {
    window: Option<Arc<Window>>,
    state: Option<AppState>,
    // GPU resources
    surface: Option<wgpu::Surface<'static>>,
    device: Option<wgpu::Device>,
    queue: Option<wgpu::Queue>,
    config: Option<wgpu::SurfaceConfiguration>,
    // Renderers
    cloth_renderer: Option<ClothRenderer>,
    pattern_renderer: Option<PatternRenderer>,
    // egui
    egui_state: Option<egui_winit::State>,
    egui_renderer: Option<egui_wgpu::Renderer>,
}

pub fn run() {
    let event_loop = EventLoop::new().expect("Failed to create event loop");
    let mut app = App::new();
    event_loop.run_app(&mut app).expect("Event loop failed");
}

impl App {
    fn new() -> Self {
        Self {
            window: None,
            state: None,
            surface: None,
            device: None,
            queue: None,
            config: None,
            cloth_renderer: None,
            pattern_renderer: None,
            egui_state: None,
            egui_renderer: None,
        }
    }
}

impl AppState {
    fn new() -> Self {
        let pattern = Pattern::t_shirt();
        let simulation = Simulation::from_pattern(&pattern);
        let camera = Camera3D::new();

        Self {
            pattern,
            simulation,
            camera,
            view_mode: ViewMode::Cloth3D,
            simulating: true,
            pattern_scale: 8.0,
            pattern_pan: [0.0, 0.0],
            fps: 0.0,
            last_frame: Instant::now(),
            frame_count: 0,
            fps_timer: Instant::now(),
            mouse_dragging: false,
            last_mouse_pos: None,
        }
    }

    /// Rebuild the simulation from the current pattern.
    pub fn rebuild_simulation(&mut self) {
        self.simulation = Simulation::from_pattern(&self.pattern);
    }

    /// Start with a blank pattern.
    pub fn new_pattern(&mut self) {
        self.pattern = Pattern::new();
        self.simulation = Simulation::from_pattern(&self.pattern);
    }

    /// Load the default t-shirt pattern.
    pub fn load_t_shirt(&mut self) {
        self.pattern = Pattern::t_shirt();
        self.rebuild_simulation();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("Cleo 3D — Fashion Design")
                        .with_inner_size(winit::dpi::LogicalSize::new(1400.0, 900.0)),
                )
                .expect("Failed to create window"),
        );

        // Initialize WGPU
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window.clone()).expect("Failed to create surface");

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("No suitable GPU adapter found");

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor::default(),
            None,
        ))
        .expect("Failed to create device");

        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats[0];
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        // Create renderers
        let cloth_renderer = ClothRenderer::new(&device, &queue, format);
        let pattern_renderer = PatternRenderer::new(&device, &queue, format);

        // Initialize egui
        let egui_state = egui_winit::State::new(
            egui::Context::default(),
            egui::ViewportId::default(),
            &window,
            None,
            None,
            None,
        );
        let egui_renderer = egui_wgpu::Renderer::new(&device, format, None, 1, false);

        let state = AppState::new();

        self.window = Some(window);
        self.state = Some(state);
        self.surface = Some(surface);
        self.device = Some(device);
        self.queue = Some(queue);
        self.config = Some(config);
        self.cloth_renderer = Some(cloth_renderer);
        self.pattern_renderer = Some(pattern_renderer);
        self.egui_state = Some(egui_state);
        self.egui_renderer = Some(egui_renderer);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        // Pass events to egui first
        if let (Some(window), Some(egui_state)) = (&self.window, &mut self.egui_state) {
            let _ = egui_state.on_window_event(window, &event);
        }

        let state = match &mut self.state {
            Some(s) => s,
            None => return,
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),

            WindowEvent::Resized(size) => {
                if let (Some(surface), Some(device), Some(config)) =
                    (&self.surface, &self.device, &mut self.config)
                {
                    if size.width > 0 && size.height > 0 {
                        config.width = size.width;
                        config.height = size.height;
                        surface.configure(device, config);
                        state.camera.aspect = size.width as f32 / size.height as f32;
                    }
                }
            }

            WindowEvent::KeyboardInput {
                event: KeyEvent { physical_key: PhysicalKey::Code(key), state: keystate, .. },
                ..
            } => {
                if keystate == ElementState::Pressed {
                    match key {
                        KeyCode::Escape => event_loop.exit(),
                        KeyCode::Space => state.simulating = !state.simulating,
                        KeyCode::KeyR => state.rebuild_simulation(),
                        KeyCode::KeyV => {
                            state.view_mode = match state.view_mode {
                                ViewMode::Pattern2D => ViewMode::Cloth3D,
                                ViewMode::Cloth3D => ViewMode::Pattern2D,
                            };
                        }
                        _ => {}
                    }
                }
            }

            WindowEvent::MouseInput { button: MouseButton::Left, state: keystate, .. } => {
                state.mouse_dragging = keystate == ElementState::Pressed;
                if !state.mouse_dragging {
                    state.last_mouse_pos = None;
                }
            }

            WindowEvent::CursorMoved { position, .. } => {
                if state.mouse_dragging {
                    if let Some(last) = state.last_mouse_pos {
                        let dx = (position.x - last.x) as f32;
                        let dy = (position.y - last.y) as f32;

                        if state.view_mode == ViewMode::Cloth3D {
                            state.camera.orbit(dx * 0.01, -dy * 0.01);
                        } else {
                            state.pattern_pan[0] += dx * 0.02 / state.pattern_scale;
                            state.pattern_pan[1] -= dy * 0.02 / state.pattern_scale;
                        }
                    }
                    state.last_mouse_pos = Some(position);
                }
            }

            WindowEvent::MouseWheel { delta: MouseScrollDelta::LineDelta(_, dy), .. } => {
                if state.view_mode == ViewMode::Cloth3D {
                    state.camera.zoom(-dy);
                } else {
                    state.pattern_scale = (state.pattern_scale * (1.0 + dy * 0.1)).clamp(1.0, 20.0);
                }
            }

            WindowEvent::RedrawRequested => {
                state.update();
                self.render();
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }

            _ => {}
        }
    }
}

impl AppState {
    /// Update simulation and track FPS.
    fn update(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().min(0.033); // Cap at ~30fps worth of physics
        self.last_frame = now;

        // FPS counter
        self.frame_count += 1;
        let fps_elapsed = (now - self.fps_timer).as_secs_f64();
        if fps_elapsed >= 1.0 {
            self.fps = self.frame_count as f64 / fps_elapsed;
            self.frame_count = 0;
            self.fps_timer = now;
        }

        // Step simulation
        if self.simulating {
            // Run multiple small steps for stability
            let sub_steps = 4;
            let sub_dt = dt / sub_steps as f32;
            for _ in 0..sub_steps {
                self.simulation.step(sub_dt);
            }
        }
    }
}

impl App {
    /// Render one frame.
    fn render(&mut self) {
        let state = match &self.state {
            Some(s) => s,
            None => return,
        };

        let surface = match &self.surface {
            Some(s) => s,
            None => return,
        };

        let device = match &self.device {
            Some(d) => d,
            None => return,
        };

        let queue = match &self.queue {
            Some(q) => q,
            None => return,
        };

        // Get surface texture
        let output = match surface.get_current_texture() {
            Ok(t) => t,
            Err(_) => {
                if let Some(config) = &self.config {
                    surface.configure(device, config);
                }
                return;
            }
        };

        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Frame Encoder"),
        });

        // Render the 3D or 2D view
        match state.view_mode {
            ViewMode::Cloth3D => {
                if let Some(renderer) = &self.cloth_renderer {
                    renderer.render(&state.simulation, &state.camera, &mut encoder, &view);
                }
            }
            ViewMode::Pattern2D => {
                if let Some(renderer) = &self.pattern_renderer {
                    renderer.render(
                        &state.pattern,
                        state.pattern_scale,
                        state.pattern_pan,
                        &mut encoder,
                        &view,
                    );
                }
            }
        }

        // Submit
        queue.submit(std::iter::once(encoder.finish()));
        output.present();
    }
}
