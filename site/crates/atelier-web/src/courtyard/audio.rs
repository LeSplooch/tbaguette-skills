//! 16-bit SNES/GBA Web Audio chiptune synthesizer & cozy autumn music-box loop.
//! Zero external audio assets — everything is generated procedurally in pure Rust.

use web_sys::{AudioContext, OscillatorType};

use crate::dom::window;

const AUDIO_STORAGE_KEY: &str = "tbaguette-audio-mode";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioMode {
    Off,
    Sfx,
    Music,
}

impl AudioMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::Sfx,
            Self::Sfx => Self::Music,
            Self::Music => Self::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "♪ OFF",
            Self::Sfx => "♪ SFX",
            Self::Music => "♪ BGM",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Sfx => "sfx",
            Self::Music => "music",
        }
    }

    fn from_str(s: &str) -> Self {
        match s {
            "sfx" => Self::Sfx,
            "music" => Self::Music,
            _ => Self::Off,
        }
    }
}

/// Soft cozy D-major/B-minor autumn town music-box melody (Hz, 0 = rest).
const BGM_MELODY: [f32; 16] = [
    587.33, 0.0, 493.88, 587.33, 659.25, 0.0, 587.33, 493.88,
    440.00, 0.0, 392.00, 440.00, 493.88, 0.0, 0.0, 369.99,
];
const BGM_BASS: [f32; 16] = [
    293.66, 0.0, 0.0, 0.0, 246.94, 0.0, 0.0, 0.0,
    220.00, 0.0, 0.0, 0.0, 196.00, 0.0, 220.00, 0.0,
];

pub struct SoundEngine {
    pub mode: AudioMode,
    ctx: Option<AudioContext>,
    bgm_timer: f32,
    bgm_step: usize,
    foot_timer: f32,
}

impl SoundEngine {
    pub fn load() -> Self {
        let mode = window()
            .ok()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(AUDIO_STORAGE_KEY).ok().flatten())
            .map(|v| AudioMode::from_str(&v))
            .unwrap_or(AudioMode::Off);
        Self {
            mode,
            ctx: None,
            bgm_timer: 0.0,
            bgm_step: 0,
            foot_timer: 0.0,
        }
    }

    pub fn set_mode(&mut self, mode: AudioMode) {
        self.mode = mode;
        if let Ok(w) = window()
            && let Ok(Some(s)) = w.local_storage()
        {
            let _ = s.set_item(AUDIO_STORAGE_KEY, mode.as_str());
        }
        if mode != AudioMode::Off {
            self.ensure_ctx();
            self.menu_confirm();
        }
    }

    pub fn cycle(&mut self) -> AudioMode {
        let next = self.mode.cycle();
        self.set_mode(next);
        next
    }

    fn ensure_ctx(&mut self) -> Option<&AudioContext> {
        if self.ctx.is_none() {
            self.ctx = AudioContext::new().ok();
        }
        let ctx = self.ctx.as_ref()?;
        let _ = ctx.resume();
        Some(ctx)
    }

    fn tone(&mut self, freq_hz: f32, delay_s: f64, dur_s: f64, wave: OscillatorType, vol: f32) {
        if self.mode == AudioMode::Off || freq_hz <= 0.0 {
            return;
        }
        let Some(ctx) = self.ensure_ctx() else {
            return;
        };
        let Ok(osc) = ctx.create_oscillator() else {
            return;
        };
        let Ok(gain) = ctx.create_gain() else {
            return;
        };
        osc.set_type(wave);
        let t0 = ctx.current_time() + delay_s;
        let _ = osc.frequency().set_value_at_time(freq_hz, t0);
        let _ = gain.gain().set_value_at_time(0.0001, t0);
        let _ = gain.gain().linear_ramp_to_value_at_time(vol, t0 + 0.008);
        let _ = gain.gain().exponential_ramp_to_value_at_time(0.0008, t0 + dur_s);
        let _ = osc.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&ctx.destination());
        let _ = osc.start_with_when(t0);
        let _ = osc.stop_with_when(t0 + dur_s + 0.02);
    }

    pub fn step_footstep(&mut self, dt: f32, walking: bool, wood_floor: bool) {
        if !walking || self.mode == AudioMode::Off {
            self.foot_timer = 0.0;
            return;
        }
        self.foot_timer -= dt;
        if self.foot_timer <= 0.0 {
            self.foot_timer = 0.28;
            let f = if wood_floor { 148.0 } else { 196.0 };
            self.tone(f, 0.0, 0.045, OscillatorType::Triangle, 0.022);
        }
    }

    pub fn step_bgm(&mut self, dt: f32, tab_hidden: bool) {
        if self.mode != AudioMode::Music || tab_hidden {
            return;
        }
        self.bgm_timer -= dt;
        if self.bgm_timer <= 0.0 {
            self.bgm_timer = 0.36;
            let mel = BGM_MELODY[self.bgm_step];
            let bas = BGM_BASS[self.bgm_step];
            if mel > 0.0 {
                self.tone(mel, 0.0, 0.32, OscillatorType::Triangle, 0.024);
            }
            if bas > 0.0 {
                self.tone(bas, 0.0, 0.56, OscillatorType::Sine, 0.022);
            }
            self.bgm_step = (self.bgm_step + 1) % BGM_MELODY.len();
        }
    }

    pub fn talk_blip(&mut self, pitch_shift: f32) {
        self.tone(360.0 + pitch_shift, 0.0, 0.036, OscillatorType::Square, 0.022);
    }

    pub fn menu_move(&mut self) {
        self.tone(520.0, 0.0, 0.04, OscillatorType::Square, 0.026);
    }

    pub fn menu_confirm(&mut self) {
        self.tone(659.25, 0.0, 0.07, OscillatorType::Square, 0.03);
        self.tone(880.0, 0.055, 0.11, OscillatorType::Triangle, 0.04);
    }

    pub fn menu_close(&mut self) {
        self.tone(392.0, 0.0, 0.07, OscillatorType::Triangle, 0.032);
    }

    pub fn door_transition(&mut self) {
        self.tone(293.66, 0.0, 0.09, OscillatorType::Triangle, 0.045);
        self.tone(369.99, 0.07, 0.09, OscillatorType::Triangle, 0.045);
        self.tone(440.00, 0.14, 0.16, OscillatorType::Triangle, 0.05);
    }

    pub fn cat_purr(&mut self) {
        self.tone(523.25, 0.0, 0.12, OscillatorType::Triangle, 0.06);
        self.tone(659.25, 0.09, 0.16, OscillatorType::Triangle, 0.055);
        self.tone(783.99, 0.18, 0.22, OscillatorType::Sine, 0.045);
    }

    pub fn sigil_chime(&mut self) {
        self.tone(440.0, 0.0, 0.18, OscillatorType::Triangle, 0.05);
        self.tone(554.37, 0.08, 0.20, OscillatorType::Triangle, 0.05);
        self.tone(659.25, 0.16, 0.26, OscillatorType::Sine, 0.05);
    }

    pub fn stamp_fanfare(&mut self) {
        self.tone(523.25, 0.0, 0.09, OscillatorType::Square, 0.035);
        self.tone(659.25, 0.08, 0.09, OscillatorType::Square, 0.035);
        self.tone(783.99, 0.16, 0.09, OscillatorType::Square, 0.035);
        self.tone(1046.50, 0.24, 0.28, OscillatorType::Triangle, 0.06);
    }
}
