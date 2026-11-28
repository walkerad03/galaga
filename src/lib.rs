use std::time::Duration;

use crate::{
    emulator::{
        DebuggerRenderer, Emulator, Harness, HarnessConfig, InputEvent, KeyCode, VramCrtRenderer,
    },
    hardware::{
        bus::{CpuId, GalagaBus},
        input::GalagaInput,
        machine::GalagaMachine,
        romset::GalagaRomSet,
        sound::GalagaSound,
        traits::{Cpu, RomSet, Sound, Video},
        video::GalagaVideo,
    },
    z80::{Z80, debugger::Debugger},
};

mod emulator;
mod hardware;
mod z80;

const TARGET_FPS: f64 = 60.61;
const NATIVE_WIDTH: u32 = 224;
const NATIVE_HEIGHT: u32 = 288;
const CYCLES_PER_FRAME: u32 = 51_200;
const CPU_CLOCK_HZ: f64 = 3_072_000.0;
const AUDIO_SAMPLE_RATE: u32 = 48_000;

impl GalagaMachine<Z80, GalagaBus<GalagaSound>, GalagaVideo> {
    pub fn new(debug_mode: bool) -> Self {
        let roms = GalagaRomSet::load_embedded();

        let machine = Self {
            cpu1: Z80::new(),
            cpu2: Z80::new(),
            cpu3: Z80::new(),
            bus: GalagaBus::new(&roms, AUDIO_SAMPLE_RATE),
            video: GalagaVideo::new(&roms),
            framebuffer: vec![0u8; 224 * 288 * 4],
            pending_vblank: false,
            total_steps: 0,
            total_cycles: 0,
            frame_cycles: 0,
            debug_mode,
            debug_text: String::new(),
        };

        machine
    }

    #[inline]
    fn single_step(&mut self) -> u32 {
        self.bus.active_cpu = CpuId::Main;
        let cycles1 = self.cpu1.step(&mut self.bus);
        if cycles1 == 0 {
            return 0;
        }

        self.total_steps += 1;
        let mut step_cycles = cycles1;

        if let Some(rem) = self.bus.cpu1_nmi_countdown {
            if cycles1 >= rem {
                self.bus.active_cpu = CpuId::Main;
                let nmi_cycles = self.cpu1.nmi(&mut self.bus);
                step_cycles += nmi_cycles;

                if (self.bus.ctrl_06xx & 0x0F) != 0 {
                    self.bus.cpu1_nmi_countdown = Some(256);
                } else {
                    self.bus.cpu1_nmi_countdown = None;
                }
            } else {
                self.bus.cpu1_nmi_countdown = Some(rem - cycles1);
            }
        }
        if self.bus.sub_cpus_reset {
            self.cpu2 = Z80::new();
            self.cpu3 = Z80::new();
        } else {
            self.bus.active_cpu = CpuId::Sub;
            self.cpu2.step(&mut self.bus);

            self.bus.active_cpu = CpuId::Sound;
            self.cpu3.step(&mut self.bus);
        }

        if self.frame_cycles + step_cycles >= CYCLES_PER_FRAME {
            self.frame_cycles = (self.frame_cycles + step_cycles) - CYCLES_PER_FRAME;
            self.pending_vblank = true;
        } else {
            self.frame_cycles += step_cycles;
        }

        if self.pending_vblank {
            self.pending_vblank = false;

            if self.bus.irq_enable[CpuId::Main as usize] && self.cpu1.state.iff1 {
                self.bus.active_cpu = CpuId::Main;
                let irq_cycles = self.cpu1.interrupt(&mut self.bus, 0xFF);
                step_cycles += irq_cycles;
                self.frame_cycles += irq_cycles;
            }

            if !self.bus.sub_cpus_reset
                && self.bus.irq_enable[CpuId::Sub as usize]
                && self.cpu2.state.iff1
            {
                self.bus.active_cpu = CpuId::Sub;
                self.cpu2.interrupt(&mut self.bus, 0xFF);
            }

            if !self.bus.sub_cpus_reset && self.bus.irq_enable[CpuId::Sound as usize] {
                self.bus.active_cpu = CpuId::Sound;
                self.cpu3.nmi(&mut self.bus);
            }
        }

        self.total_cycles += step_cycles as u64;
        self.bus.sound.step(step_cycles);

        step_cycles
    }
}

impl Emulator for GalagaMachine<Z80, GalagaBus<GalagaSound>, GalagaVideo> {
    fn dimensions(&self) -> (u32, u32) {
        (NATIVE_WIDTH, NATIVE_HEIGHT)
    }

    fn step(&mut self, dt: Duration) {
        if self.debug_mode {
            for _ in 0..CYCLES_PER_FRAME {
                let cycles = self.single_step();
                if cycles == 0 {
                    break;
                }
            }
            self.debug_text = self.get_cpu_state();
        } else {
            let clamped_dt = dt.as_secs_f64().min(0.05);
            let target_cycles = (CPU_CLOCK_HZ * clamped_dt).round() as u32;
            let mut executed = 0;

            while executed < target_cycles {
                let cycles = self.single_step();
                if cycles == 0 {
                    break;
                }
                executed += cycles;
            }

            self.video.render_frame(
                &self.bus.shared_ram,
                &self.bus.starfield_regs,
                &mut self.framebuffer,
            );
        }
    }

    fn handle_input(&mut self, event: InputEvent) {
        let (key, pressed) = match event {
            InputEvent::KeyDown(k) => (k, true),
            InputEvent::KeyUp(k) => (k, false),
        };

        match key {
            KeyCode::Left => self.bus.set_input(GalagaInput::Left, pressed),
            KeyCode::Right => self.bus.set_input(GalagaInput::Right, pressed),
            KeyCode::Up | KeyCode::Space => self.bus.set_input(GalagaInput::Fire, pressed),
            KeyCode::Coin => self.bus.set_input(GalagaInput::Coin, pressed),
            KeyCode::P1 | KeyCode::Start => self.bus.set_input(GalagaInput::Start1P, pressed),
            KeyCode::P2 => self.bus.set_input(GalagaInput::Start2P, pressed),
            _ => (),
        }
    }

    fn video_buffer(&self) -> &[u8] {
        if self.debug_mode {
            self.debug_text.as_bytes()
        } else {
            &self.framebuffer
        }
    }

    fn drain_audio(&mut self, out: &mut Vec<f32>) {
        out.append(&mut self.bus.sound.sample_buffer);
    }

    fn on_start(&mut self) {
        let _ = self.bus.load_nvram();
    }

    fn on_exit(&mut self) {
        if let Err(e) = self.bus.save_nvram() {
            eprintln!("Failed to save high scores: {e}");
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct RunConfig {
    pub debug_mode: bool,
}

pub fn run(run_config: RunConfig) -> anyhow::Result<()> {
    env_logger::init();

    let emu = GalagaMachine::new(run_config.debug_mode);
    let config = HarnessConfig {
        title: "Galaga (1981)".into(),
        scale: 3.0,
        target_fps: TARGET_FPS,
    };

    if run_config.debug_mode {
        Harness::<_, DebuggerRenderer>::new(emu, config).run()
    } else {
        Harness::<_, VramCrtRenderer>::new(emu, config).run()
    }
}
