use crate::hardware::traits::Sound;

pub const WSG_CLOCK_HZ: u32 = 96_000;
pub const CPU_TSTATES_PER_WSG_TICK: u32 = 32;

#[derive(Default, Clone, Copy)]
pub struct Voice {
    pub acc: u32,
    pub freq: u32,
    pub volume: u8,
    pub waveform: u8,
}

pub struct GalagaSound {
    waveforms: [[u8; 32]; 8],
    pub voices: [Voice; 3],
    pub enabled: bool,

    tstate_accum: u32,
    output_sample_rate: u32,
    resample_accum: u64,
    sample_sum: f32,
    sample_count: u32,
    pub sample_buffer: Vec<f32>,
}

impl GalagaSound {
    #[inline]
    fn write_nibble(target: &mut u32, nibble_idx: u32, nibble: u32) {
        let shift = nibble_idx * 4;
        *target = (*target & !(0x0F << shift)) | ((nibble & 0x0F) << shift);
    }

    #[inline]
    fn tick_96khz(&mut self) -> f32 {
        if !self.enabled {
            return 0.0;
        }

        let mut mixed: i32 = 0;
        for v in &mut self.voices {
            if v.freq == 0 || v.volume == 0 {
                continue;
            }
            v.acc = (v.acc.wrapping_add(v.freq)) & 0x000F_FFFF;
            let idx = ((v.acc >> 15) & 0x1F) as usize;
            let sample = self.waveforms[v.waveform as usize][idx] as i32 - 8;
            mixed += sample * (v.volume as i32);
        }

        // Max theoretical excursion is 3 * 8 * 15 = 360
        (mixed as f32) / 360.0
    }

    #[inline]
    fn push_96khz_sample(&mut self, sample: f32) {
        self.sample_sum += sample;
        self.sample_count += 1;
        self.resample_accum += self.output_sample_rate as u64;

        if self.resample_accum >= WSG_CLOCK_HZ as u64 {
            self.resample_accum -= WSG_CLOCK_HZ as u64;
            let avg = self.sample_sum / (self.sample_count as f32);
            self.sample_buffer.push(avg);
            self.sample_sum = 0.0;
            self.sample_count = 0;
        }
    }
}

impl Sound for GalagaSound {
    fn new(prom_1m: &[u8], output_sample_rate: u32) -> Self {
        let mut waveforms = [[0u8; 32]; 8];
        for w in 0..8 {
            for s in 0..32 {
                waveforms[w][s] = prom_1m[w * 32 + s] & 0x0F;
            }
        }

        Self {
            waveforms,
            voices: [Voice::default(); 3],
            enabled: true,
            tstate_accum: 0,
            output_sample_rate,
            resample_accum: 0,
            sample_sum: 0.0,
            sample_count: 0,
            sample_buffer: Vec::with_capacity(2048),
        }
    }

    fn write_register(&mut self, offset: u16, val: u8) {
        let nibble = (val & 0x0F) as u32;
        match offset {
            // Voice 1 (20-bit acc/freq)
            0x00..=0x04 => Self::write_nibble(&mut self.voices[0].acc, offset as u32, nibble),
            0x05 => self.voices[0].waveform = (nibble & 0x07) as u8,
            0x10..=0x14 => {
                Self::write_nibble(&mut self.voices[0].freq, (offset - 0x10) as u32, nibble)
            }
            0x15 => self.voices[0].volume = nibble as u8,

            // Voice 2 (16-bit acc/freq at nibbles 0..=3)
            0x06..=0x09 => {
                Self::write_nibble(&mut self.voices[1].acc, (offset - 0x06 + 1) as u32, nibble)
            }
            0x0A => self.voices[1].waveform = (nibble & 0x07) as u8,
            0x16..=0x19 => {
                Self::write_nibble(&mut self.voices[1].freq, (offset - 0x16 + 1) as u32, nibble)
            }
            0x1A => self.voices[1].volume = nibble as u8,

            // Voice 3 (16-bit acc/freq at nibbles 0..=3)
            0x0B..=0x0E => {
                Self::write_nibble(&mut self.voices[2].acc, (offset - 0x0B + 1) as u32, nibble)
            }
            0x0F => self.voices[2].waveform = (nibble & 0x07) as u8,
            0x1B..=0x1E => {
                Self::write_nibble(&mut self.voices[2].freq, (offset - 0x1B + 1) as u32, nibble)
            }
            0x1F => self.voices[2].volume = nibble as u8,

            _ => {}
        }
    }

    fn step(&mut self, cpu_tstates: u32) {
        self.tstate_accum += cpu_tstates;
        while self.tstate_accum >= CPU_TSTATES_PER_WSG_TICK {
            self.tstate_accum -= CPU_TSTATES_PER_WSG_TICK;
            let raw = self.tick_96khz();
            self.push_96khz_sample(raw);
        }
    }
}
