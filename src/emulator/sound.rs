use rodio::buffer::SamplesBuffer;
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};
use std::num::{NonZeroU16, NonZeroU32};

pub const AUDIO_SAMPLE_RATE: u32 = 48_000;
const MONO_CHANNELS: NonZeroU16 = NonZeroU16::new(1).unwrap();
const AUDIO_SAMPLE_RATE_NZ: NonZeroU32 = NonZeroU32::new(AUDIO_SAMPLE_RATE).unwrap();

pub struct RodioPcmBackend {
    _sink: MixerDeviceSink,
    player: Player,
}

impl RodioPcmBackend {
    pub fn new() -> anyhow::Result<Self> {
        let mut sink = DeviceSinkBuilder::open_default_sink()?;
        sink.log_on_drop(false);

        let player = Player::connect_new(&sink.mixer());
        player.set_volume(1.0);

        Ok(Self {
            _sink: sink,
            player,
        })
    }

    pub fn push_samples(&self, samples: &[f32]) {
        if samples.is_empty() || self.player.len() > 6 {
            return;
        }

        let source = SamplesBuffer::new(MONO_CHANNELS, AUDIO_SAMPLE_RATE_NZ, samples.to_vec());
        self.player.append(source);
    }
}
