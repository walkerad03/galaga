use crate::hardware::traits::{Bus, Cpu, Sound, Video};

pub struct GalagaMachine<C: Cpu, B: Bus, V: Video, S: Sound> {
    pub cpu1: C,
    pub cpu2: C,
    pub cpu3: C,
    pub bus: B,
    pub video: V,
    pub sound: S,
    pub framebuffer: Vec<u8>,

    pub pending_vblank: bool,
    pub total_steps: u64,
    pub total_cycles: u64,
    pub frame_cycles: u32,

    pub debug_mode: bool,
    pub debug_text: String,
}
