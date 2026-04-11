use std::sync::{Arc, Mutex};
use crate::music;

const SAMPLE_RATE: f32 = 44100.0;
const NUM_CHANNELS: usize = 4;

#[derive(Clone, Copy)]
pub enum Waveform {
    Square,
    Triangle,
    Noise,
    Pulse,
}

#[derive(Clone, Copy)]
struct Envelope {
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    phase: f32,
    released: bool,
    level: f32,
}

impl Envelope {
    fn new() -> Self {
        Self {
            attack: 0.01, decay: 0.1, sustain: 0.6, release: 0.05,
            phase: 0.0, released: false, level: 0.0,
        }
    }

    fn trigger(&mut self) {
        self.phase = 0.0;
        self.released = false;
    }

    fn release_note(&mut self) {
        self.released = true;
        self.phase = 0.0;
    }

    fn advance(&mut self, dt: f32) -> f32 {
        self.phase += dt;
        self.level = if self.released {
            (1.0 - self.phase / self.release.max(0.001)).max(0.0) * self.sustain
        } else if self.phase < self.attack {
            self.phase / self.attack.max(0.001)
        } else if self.phase < self.attack + self.decay {
            let t = (self.phase - self.attack) / self.decay.max(0.001);
            1.0 - t * (1.0 - self.sustain)
        } else {
            self.sustain
        };
        self.level
    }
}

#[derive(Clone)]
struct Channel {
    phase: f32,
    frequency: f32,
    waveform: Waveform,
    envelope: Envelope,
    volume: f32,
    active: bool,
    noise_state: u32,
}

impl Channel {
    fn new() -> Self {
        Self {
            phase: 0.0, frequency: 0.0, waveform: Waveform::Square,
            envelope: Envelope::new(), volume: 0.5, active: false,
            noise_state: 0xACE1,
        }
    }

    fn next_sample(&mut self, dt: f32) -> f32 {
        if !self.active { return 0.0; }

        let env = self.envelope.advance(dt);
        if env <= 0.0 && self.envelope.released {
            self.active = false;
            return 0.0;
        }

        let wave = match self.waveform {
            Waveform::Square => if self.phase < 0.5 { 0.8 } else { -0.8 },
            Waveform::Triangle => 2.0 * (2.0 * (self.phase - 0.5).abs() - 0.5) * 0.9,
            Waveform::Noise => {
                let bit = ((self.noise_state >> 0) ^ (self.noise_state >> 1)) & 1;
                self.noise_state = (self.noise_state >> 1) | (bit << 15);
                if self.noise_state & 1 == 0 { 0.5 } else { -0.5 }
            }
            Waveform::Pulse => if self.phase < 0.25 { 0.8 } else { -0.8 },
        };

        self.phase += self.frequency / SAMPLE_RATE;
        if self.phase >= 1.0 { self.phase -= 1.0; }

        wave * env * self.volume
    }

    fn play_note(&mut self, midi_note: u8, waveform: Waveform, volume: f32) {
        if midi_note == 0 {
            self.envelope.release_note();
            return;
        }
        self.frequency = 440.0 * 2.0f32.powf((midi_note as f32 - 69.0) / 12.0);
        self.waveform = waveform;
        self.volume = volume;
        self.active = true;
        self.envelope.trigger();

        // Envelope shape depends on waveform type
        match waveform {
            Waveform::Noise => {
                self.envelope.attack = 0.001;
                self.envelope.decay = 0.08;
                self.envelope.sustain = 0.0;
                self.envelope.release = 0.01;
            }
            Waveform::Square | Waveform::Pulse => {
                self.envelope.attack = 0.01;
                self.envelope.decay = 0.15;
                self.envelope.sustain = 0.5;
                self.envelope.release = 0.08;
            }
            Waveform::Triangle => {
                self.envelope.attack = 0.01;
                self.envelope.decay = 0.2;
                self.envelope.sustain = 0.7;
                self.envelope.release = 0.1;
            }
        }
    }
}

/// A one-shot sound effect played on top of the music.
#[derive(Clone)]
struct SfxVoice {
    phase: f32,
    freq: f32,
    freq_slide: f32, // Hz per sample (for pitch bends)
    life: f32,       // remaining seconds
    volume: f32,
    waveform: Waveform,
}

impl SfxVoice {
    fn sample(&mut self, dt: f32) -> f32 {
        if self.life <= 0.0 { return 0.0; }
        self.life -= dt;
        let wave = match self.waveform {
            Waveform::Square => if self.phase < 0.5 { 0.6 } else { -0.6 },
            Waveform::Triangle => 2.0 * (2.0 * (self.phase - 0.5).abs() - 0.5) * 0.7,
            Waveform::Noise => {
                // Simple hash-based noise
                let n = (self.phase * 1000.0) as u32;
                let h = n.wrapping_mul(0x45d9f3b).wrapping_add(n >> 16);
                if h & 1 == 0 { 0.4 } else { -0.4 }
            }
            Waveform::Pulse => if self.phase < 0.25 { 0.6 } else { -0.6 },
        };
        self.phase += self.freq / SAMPLE_RATE;
        if self.phase >= 1.0 { self.phase -= 1.0; }
        self.freq += self.freq_slide;
        self.freq = self.freq.max(20.0);
        let fade = (self.life * 20.0).min(1.0); // quick fade at end
        wave * self.volume * fade
    }
}

pub struct MusicEngine {
    channels: [Channel; NUM_CHANNELS],
    song: &'static [music::SongRow],
    position: usize,
    tick_counter: f32,
    samples_per_tick: f32,
    pub muted: bool,
    sfx: Vec<SfxVoice>,
}

impl MusicEngine {
    pub fn new() -> Self {
        let bpm = 140.0;
        let ticks_per_beat = 4.0;
        Self {
            channels: [Channel::new(), Channel::new(), Channel::new(), Channel::new()],
            song: &music::TITLE_SONG,
            position: 0,
            tick_counter: 0.0,
            samples_per_tick: SAMPLE_RATE * 60.0 / (bpm * ticks_per_beat),
            muted: true,
            sfx: Vec::new(),
        }
    }

    pub fn set_song(&mut self, song: &'static [music::SongRow]) {
        self.song = song;
        self.position = 0;
        self.tick_counter = 0.0;
        for ch in &mut self.channels {
            ch.active = false;
        }
    }

    /// Skill assignment blip — short rising tone
    pub fn play_assign(&mut self) {
        self.sfx.push(SfxVoice {
            phase: 0.0, freq: 600.0, freq_slide: 3.0,
            life: 0.08, volume: 0.4, waveform: Waveform::Square,
        });
    }

    /// Lemming saved — happy ascending arpeggio
    pub fn play_saved(&mut self) {
        for (i, &f) in [523.0, 659.0, 784.0].iter().enumerate() {
            self.sfx.push(SfxVoice {
                phase: 0.0, freq: f, freq_slide: 0.0,
                life: 0.1 + i as f32 * 0.05, volume: 0.3, waveform: Waveform::Triangle,
            });
        }
    }

    /// Lemming splat — descending noise burst
    pub fn play_splat(&mut self) {
        self.sfx.push(SfxVoice {
            phase: 0.0, freq: 200.0, freq_slide: -2.0,
            life: 0.15, volume: 0.5, waveform: Waveform::Noise,
        });
    }

    /// Explosion — low boom
    pub fn play_explosion(&mut self) {
        self.sfx.push(SfxVoice {
            phase: 0.0, freq: 80.0, freq_slide: -0.5,
            life: 0.25, volume: 0.5, waveform: Waveform::Noise,
        });
        self.sfx.push(SfxVoice {
            phase: 0.0, freq: 120.0, freq_slide: -1.0,
            life: 0.15, volume: 0.3, waveform: Waveform::Square,
        });
    }

    /// Level complete — fanfare
    pub fn play_win(&mut self) {
        for (i, &f) in [523.0, 659.0, 784.0, 1047.0].iter().enumerate() {
            self.sfx.push(SfxVoice {
                phase: 0.0, freq: f, freq_slide: 0.0,
                life: 0.2 + i as f32 * 0.08, volume: 0.35, waveform: Waveform::Square,
            });
        }
    }

    fn advance_sequencer(&mut self) {
        if self.song.is_empty() { return; }
        let row = &self.song[self.position];
        for (i, &(note, waveform_id, vol)) in row.notes.iter().enumerate() {
            if note != 255 {
                let wf = match waveform_id {
                    0 => Waveform::Square,
                    1 => Waveform::Triangle,
                    2 => Waveform::Noise,
                    _ => Waveform::Pulse,
                };
                self.channels[i].play_note(note, wf, vol as f32 / 255.0);
            }
        }
        self.position = (self.position + 1) % self.song.len();
    }

    fn fill_buffer(&mut self, data: &mut [f32]) {
        let dt = 1.0 / SAMPLE_RATE;
        for frame in data.chunks_mut(2) {
            self.tick_counter += 1.0;
            if self.tick_counter >= self.samples_per_tick {
                self.tick_counter -= self.samples_per_tick;
                self.advance_sequencer();
            }

            let sample = if self.muted {
                // Still process SFX timers even when muted so they expire
                for sfx in &mut self.sfx { sfx.life -= dt; }
                self.sfx.retain(|s| s.life > 0.0);
                0.0
            } else {
                let mut mix = 0.0f32;
                for ch in &mut self.channels {
                    mix += ch.next_sample(dt);
                }
                // Mix in sound effects
                for sfx in &mut self.sfx {
                    mix += sfx.sample(dt);
                }
                self.sfx.retain(|s| s.life > 0.0);
                (mix * 0.2).clamp(-1.0, 1.0)
            };

            frame[0] = sample;
            if frame.len() > 1 { frame[1] = sample; }
        }
    }
}

/// Start audio playback. Returns the shared engine handle.
pub fn start() -> Arc<Mutex<MusicEngine>> {
    let engine = Arc::new(Mutex::new(MusicEngine::new()));
    let engine_clone = Arc::clone(&engine);

    let params = tinyaudio::OutputDeviceParameters {
        channels_count: 2,
        sample_rate: SAMPLE_RATE as usize,
        channel_sample_count: 1024,
    };

    // Run audio device — tinyaudio manages its own thread
    match tinyaudio::run_output_device(params, move |data| {
        if let Ok(mut eng) = engine_clone.try_lock() {
            eng.fill_buffer(data);
        } else {
            for s in data.iter_mut() { *s = 0.0; }
        }
    }) {
        Ok(device) => {
            // Leak the device handle to keep audio playing for the lifetime of the program
            std::mem::forget(device);
        }
        Err(e) => {
            eprintln!("Failed to start audio: {}", e);
        }
    }

    engine
}
