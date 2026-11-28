use anyhow::Result;
use std::{sync::Arc, time::Duration};
use winit::window::Window;

use crate::emulator::InputEvent;

pub trait Emulator {
    fn dimensions(&self) -> (u32, u32);
    fn step(&mut self, dt: Duration);
    fn handle_input(&mut self, event: InputEvent);
    fn video_buffer(&self) -> &[u8];
    fn drain_audio(&mut self, _out: &mut Vec<f32>) {}
    fn on_start(&mut self) {}
    fn on_exit(&mut self) {}
}

pub trait Renderer: Sized {
    fn init(window: Arc<Window>, native_width: u32, native_height: u32) -> Result<Self>;

    fn resize(&mut self, width: u32, height: u32);

    fn render(&mut self, video_buffer: &[u8]) -> Result<()>;
}
