use std::marker::PhantomData;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::emulator::sound::RodioPcmBackend;

use super::input::{InputEvent, KeyCode, translate_winit_key};
use super::traits::{Emulator, Renderer};

pub struct HarnessConfig {
    pub title: String,
    pub scale: f64,
    pub target_fps: f64,
}

pub struct Harness<E: Emulator, R: Renderer> {
    emulator: E,
    config: HarnessConfig,
    _renderer: PhantomData<R>,
}

impl<E: Emulator + 'static, R: Renderer + 'static> Harness<E, R> {
    pub fn new(emulator: E, config: HarnessConfig) -> Self {
        Self {
            emulator,
            config,
            _renderer: PhantomData,
        }
    }

    pub fn run(self) -> anyhow::Result<()> {
        let event_loop = EventLoop::new()?;
        let mut app = HarnessApp::<E, R>::new(self.emulator, self.config);
        event_loop.run_app(&mut app)?;
        Ok(())
    }
}

struct HarnessApp<E: Emulator, R: Renderer> {
    emulator: E,
    config: HarnessConfig,
    window: Option<Arc<Window>>,
    renderer: Option<R>,
    audio: Option<RodioPcmBackend>,
    audio_scratch: Vec<f32>,
    frame_duration: Duration,
    next_frame: Instant,
    last_step: Instant,
}

impl<E: Emulator, R: Renderer> HarnessApp<E, R> {
    fn new(mut emulator: E, config: HarnessConfig) -> Self {
        emulator.on_start();
        let frame_duration = Duration::from_nanos((1_000_000_000.0 / config.target_fps) as u64);
        let now = Instant::now();
        Self {
            emulator,
            config,
            window: None,
            renderer: None,
            audio: RodioPcmBackend::new().ok(),
            audio_scratch: Vec::with_capacity(2048),
            frame_duration,
            next_frame: now,
            last_step: now,
        }
    }
}

impl<E: Emulator, R: Renderer> ApplicationHandler for HarnessApp<E, R> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let (native_w, native_h) = self.emulator.dimensions();
        let attrs = Window::default_attributes()
            .with_title(&self.config.title)
            .with_inner_size(LogicalSize::new(
                f64::from(native_w) * self.config.scale,
                f64::from(native_h) * self.config.scale,
            ))
            .with_min_inner_size(LogicalSize::new(f64::from(native_w), f64::from(native_h)));

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Failed to create window"),
        );
        let renderer =
            R::init(window.clone(), native_w, native_h).expect("Failed to init renderer");

        window.request_redraw();
        self.window = Some(window);
        self.renderer = Some(renderer);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(renderer) = &mut self.renderer else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => renderer.resize(size.width, size.height),
            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(mapped) = translate_winit_key(&event) {
                    if mapped == InputEvent::KeyDown(KeyCode::Escape) {
                        event_loop.exit();
                        return;
                    }
                    self.emulator.handle_input(mapped);
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = now.duration_since(self.last_step);
                self.last_step = now;

                self.emulator.step(dt);

                if let Some(audio) = &self.audio {
                    self.audio_scratch.clear();
                    self.emulator.drain_audio(&mut self.audio_scratch);
                    audio.push_samples(&self.audio_scratch);
                }

                if let Err(e) = renderer.render(self.emulator.video_buffer()) {
                    log::error!("Render error: {e}");
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        if now >= self.next_frame {
            self.next_frame = now + self.frame_duration;
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.emulator.on_exit();
    }
}
