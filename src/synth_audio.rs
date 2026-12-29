//! Procedural darksynth soundtrack, beat-clock telemetry, and arcade SFX engine.
//!
//! Inspired by the project's one-pager audio direction ("Carpenter Brut, retro-wave
//! early 80s videogamey space vibes from temperatures 2.6K to 10 million K") and
//! heavy-metal synth fugues from the Game Design Treatment. All compositions and
//! waveforms are 100% original procedural DSP synthesized in Rust at 44.1 kHz stereo,
//! with zero external audio assets or platform-fragile audio crates.
//!
//! On Windows desktop, a low-latency triple-buffered `winmm` audio thread streams
//! real-time stereo PCM while exporting sample-accurate beat/kick/spectrum telemetry
//! for beat-synced arcade rendering. Headless runs (`--snapshot-overworld`, CI, or
//! non-Windows builds) step the same deterministic synth engine without requiring
//! hardware sound devices, and `--export-ost` renders playable 16-bit stereo WAVs.

use std::f32::consts::TAU;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub const SAMPLE_RATE: u32 = 44_100;
const SR_F: f32 = SAMPLE_RATE as f32;
const BUFFER_FRAMES: usize = 1024;
const MAX_SFX: usize = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SynthTrack {
    /// 142 BPM D-Minor / Phrygian relentless chase anthem (Run, Sally, Run! energy).
    RunSallyRun,
    /// 134 BPM C#-Harmonic-Minor cathedral organ & industrial darksynth boss theme.
    ChamberOfGuf,
    /// 114 BPM D-Aeolian 2.6K deep-space retro-wave galactic map score.
    BlightedHorizon,
    /// 138 BPM E-Dorian darksynth x Quincy cosmic funk for M3 Morph Boxing.
    MorphBoxingFunk,
    /// 150 BPM B-Phrygian-Dominant acid-darksynth frenzy for Tidal & Big Rippers.
    BigRipEschaton,
}

impl SynthTrack {
    pub const ALL: [SynthTrack; 5] = [
        Self::BlightedHorizon,
        Self::RunSallyRun,
        Self::ChamberOfGuf,
        Self::MorphBoxingFunk,
        Self::BigRipEschaton,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::RunSallyRun => "RUN, TIMMY, RUN! (142 BPM)",
            Self::ChamberOfGuf => "CHAMBER OF GUF (134 BPM)",
            Self::BlightedHorizon => "BLIGHTED HORIZON 2.6K (114 BPM)",
            Self::MorphBoxingFunk => "KAMEHAMEHA FUNK (138 BPM)",
            Self::BigRipEschaton => "PLANCK OVERDRIVE (150 BPM)",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Self::RunSallyRun => "RUN TIMMY RUN 142",
            Self::ChamberOfGuf => "CHAMBER OF GUF 134",
            Self::BlightedHorizon => "BLIGHT HORIZON 114",
            Self::MorphBoxingFunk => "KAMEHAMEHA FUNK 138",
            Self::BigRipEschaton => "PLANCK OVERDRIVE 150",
        }
    }

    pub fn file_stem(self) -> &'static str {
        match self {
            Self::RunSallyRun => "01_run_timmy_run_darksynth",
            Self::ChamberOfGuf => "02_chamber_of_guf_boss",
            Self::BlightedHorizon => "03_blighted_horizon_overworld",
            Self::MorphBoxingFunk => "04_kamehameha_funk_boxing",
            Self::BigRipEschaton => "05_planck_overdrive_big_rip",
        }
    }

    pub fn bpm(self) -> f32 {
        match self {
            Self::RunSallyRun => 142.0,
            Self::ChamberOfGuf => 134.0,
            Self::BlightedHorizon => 114.0,
            Self::MorphBoxingFunk => 138.0,
            Self::BigRipEschaton => 150.0,
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SfxKind {
    RkmFire,
    SiegeFire,
    FlakFire,
    ShieldHit,
    HullBlast,
    HawkingPop,
    TidalShear,
    MorphShift,
    BoxingPunch,
    MemeticPulse,
    BossRoar,
    Afterburner,
    UiSelect,
    VictoryFanfare,
    DefeatDrop,
}

#[derive(Clone, Copy, Debug)]
pub struct AudioTelemetry {
    pub track: SynthTrack,
    pub bpm: f32,
    pub beat_phase: f32,
    pub bar_index: u32,
    pub kick_env: f32,
    pub snare_env: f32,
    pub bass_env: f32,
    pub intensity: f32,
    pub muted: bool,
    pub volume: f32,
    pub hardware_active: bool,
    pub bars: [f32; 16],
}

impl Default for AudioTelemetry {
    fn default() -> Self {
        Self {
            track: SynthTrack::BlightedHorizon,
            bpm: SynthTrack::BlightedHorizon.bpm(),
            beat_phase: 0.0,
            bar_index: 0,
            kick_env: 0.0,
            snare_env: 0.0,
            bass_env: 0.0,
            intensity: 0.35,
            muted: false,
            volume: 0.72,
            hardware_active: false,
            bars: [0.0; 16],
        }
    }
}

#[inline]
fn midi_to_hz(note: f32) -> f32 {
    440.0 * 2.0_f32.powf((note - 69.0) / 12.0)
}

#[inline]
fn poly_blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

#[inline]
fn saw_blep(phase: f32, dt: f32) -> f32 {
    (2.0 * phase - 1.0) - poly_blep(phase, dt)
}

#[inline]
fn pulse_blep(phase: f32, dt: f32, width: f32) -> f32 {
    let raw = if phase < width { 1.0 } else { -1.0 };
    raw + poly_blep(phase, dt) - poly_blep((phase + 1.0 - width).fract(), dt)
}

#[inline]
fn fast_tanh(x: f32) -> f32 {
    // Smooth warm analog soft-clipping without harsh digital folds.
    let c = x.clamp(-6.0, 6.0);
    c.tanh()
}

/// Deterministic white-noise generator (xorshift32).
#[derive(Clone, Debug)]
struct NoiseRng(u32);

impl NoiseRng {
    fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }
    #[inline]
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// 2-pole resonant State-Variable Filter (Chamberlin / Cytomic-inspired clamped).
#[derive(Clone, Debug, Default)]
struct SvFilter {
    low: f32,
    band: f32,
}

impl SvFilter {
    #[inline]
    fn step(&mut self, input: f32, cutoff_hz: f32, resonance: f32) -> (f32, f32, f32) {
        let f = (2.0 * (std::f32::consts::PI * cutoff_hz.clamp(25.0, SR_F * 0.42) / SR_F).sin())
            .clamp(0.001, 1.25);
        let q = (1.0 - resonance.clamp(0.0, 0.92)).max(0.08);
        let high = input - self.low - q * self.band;
        self.band = (self.band + f * high).clamp(-4.0, 4.0);
        self.low = (self.low + f * self.band).clamp(-4.0, 4.0);
        (self.low, self.band, high)
    }
}

/// Short stereo ping-pong delay line for darksynth leads and arps.
#[derive(Clone, Debug)]
struct StereoDelay {
    left: Vec<f32>,
    right: Vec<f32>,
    idx_l: usize,
    idx_r: usize,
}

impl StereoDelay {
    fn new(len_l: usize, len_r: usize) -> Self {
        Self {
            left: vec![0.0; len_l.max(64)],
            right: vec![0.0; len_r.max(64)],
            idx_l: 0,
            idx_r: 0,
        }
    }

    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, feedback: f32, mix: f32) -> (f32, f32) {
        let dl = self.left[self.idx_l];
        let dr = self.right[self.idx_r];
        self.left[self.idx_l] = (in_l + dr * feedback).clamp(-2.5, 2.5);
        self.right[self.idx_r] = (in_r + dl * feedback).clamp(-2.5, 2.5);
        self.idx_l = (self.idx_l + 1) % self.left.len();
        self.idx_r = (self.idx_r + 1) % self.right.len();
        (in_l + dl * mix, in_r + dr * mix)
    }
}

#[derive(Clone, Debug)]
struct SfxVoice {
    kind: SfxKind,
    age_s: f32,
    dur_s: f32,
    phase: f32,
    phase2: f32,
    pan: f32,
    gain: f32,
}

impl SfxVoice {
    fn new(kind: SfxKind, pan: f32) -> Self {
        let (dur_s, gain) = match kind {
            SfxKind::RkmFire => (0.16, 0.42),
            SfxKind::SiegeFire => (0.42, 0.62),
            SfxKind::FlakFire => (0.24, 0.45),
            SfxKind::ShieldHit => (0.28, 0.50),
            SfxKind::HullBlast => (0.58, 0.68),
            SfxKind::HawkingPop => (0.85, 0.78),
            SfxKind::TidalShear => (0.95, 0.74),
            SfxKind::MorphShift => (0.30, 0.46),
            SfxKind::BoxingPunch => (0.22, 0.58),
            SfxKind::MemeticPulse => (0.68, 0.52),
            SfxKind::BossRoar => (0.90, 0.66),
            SfxKind::Afterburner => (0.25, 0.34),
            SfxKind::UiSelect => (0.12, 0.32),
            SfxKind::VictoryFanfare => (1.15, 0.58),
            SfxKind::DefeatDrop => (0.95, 0.56),
        };
        Self {
            kind,
            age_s: 0.0,
            dur_s,
            phase: 0.0,
            phase2: 0.0,
            pan: pan.clamp(-0.85, 0.85),
            gain,
        }
    }

    fn sample(&mut self, rng: &mut NoiseRng) -> (f32, f32) {
        let dt = 1.0 / SR_F;
        let t = self.age_s;
        let u = (t / self.dur_s).clamp(0.0, 1.0);
        let env = (1.0 - u).powf(1.6);
        let noise = rng.next_f32();

        let mono = match self.kind {
            SfxKind::RkmFire => {
                // High-voltage railgun crack + plasma snap
                let f = 1480.0 * (1.0 - u).powf(2.4) + 125.0;
                self.phase = (self.phase + f * dt).fract();
                let saw = saw_blep(self.phase, f * dt);
                let click = if t < 0.015 { noise * 1.1 } else { noise * 0.25 * (1.0 - u) };
                fast_tanh((saw * 0.7 + click) * 2.2) * env
            }
            SfxKind::SiegeFire => {
                // 6kg relativistic siege driver: massive sub punch + metallic plasma ring
                let f = 220.0 * (1.0 - u).powf(2.2) + 42.0;
                let f2 = 640.0 * (1.0 - u * 0.7);
                self.phase = (self.phase + f * dt).fract();
                self.phase2 = (self.phase2 + f2 * dt).fract();
                let sub = (self.phase * TAU).sin();
                let ring = pulse_blep(self.phase2, f2 * dt, 0.35) * (1.0 - u).powi(2);
                fast_tanh((sub * 1.2 + ring * 0.45 + noise * 0.65 * (1.0 - u).powi(3)) * 1.9) * env
            }
            SfxKind::FlakFire => {
                // Triple crisp scatter burst
                let pulse = ((t * 36.0).sin() > 0.0) as i32 as f32;
                let f = 920.0 - 520.0 * u;
                self.phase = (self.phase + f * dt).fract();
                let tone = saw_blep(self.phase, f * dt) * (0.45 + 0.55 * pulse);
                (tone * 0.6 + noise * 0.55 * (1.0 - u)) * env
            }
            SfxKind::ShieldHit => {
                // FM crystalline shield deflection + kinetic thump
                let f_mod = 520.0 + 380.0 * (1.0 - u);
                self.phase2 = (self.phase2 + f_mod * dt).fract();
                let fm = (self.phase2 * TAU).sin() * 2.4 * (1.0 - u);
                let f = 310.0 + 240.0 * (1.0 - u);
                self.phase = (self.phase + f * dt).fract();
                let bell = (self.phase * TAU + fm).sin();
                (bell * 0.75 + noise * 0.35 * (1.0 - u).powi(3)) * env
            }
            SfxKind::HullBlast => {
                // Explosive crunch + cascading rumble
                let f = 135.0 * (1.0 - u * 0.75) + 28.0;
                self.phase = (self.phase + f * dt).fract();
                let sub = (self.phase * TAU).sin();
                let grit = fast_tanh(noise * 2.8) * (1.0 - u).powf(1.2);
                fast_tanh((sub * 0.9 + grit * 0.95) * 1.7) * env
            }
            SfxKind::HawkingPop => {
                // Rising gamma chirp -> sub-bass vacuum implosion -> plasma crackle
                if u < 0.28 {
                    let ru = u / 0.28;
                    let f = 180.0 + 2600.0 * ru * ru;
                    self.phase = (self.phase + f * dt).fract();
                    (self.phase * TAU).sin() * ru
                } else {
                    let du = (u - 0.28) / 0.72;
                    let f = 110.0 * (1.0 - du).powi(2) + 26.0;
                    self.phase = (self.phase + f * dt).fract();
                    let boom = (self.phase * TAU).sin() * 1.3;
                    let crackle = noise * (1.0 - du).powf(0.9) * 0.9;
                    fast_tanh((boom + crackle) * 2.0) * (1.0 - du).powf(1.3)
                }
            }
            SfxKind::TidalShear => {
                // Deep gravitational groan + crystalline dwarf fracture
                let f = 56.0 + 38.0 * (t * 9.0).sin();
                let f2 = 1240.0 * (1.0 - u * 0.5) + 180.0 * (t * 27.0).sin();
                self.phase = (self.phase + f * dt).fract();
                self.phase2 = (self.phase2 + f2 * dt).fract();
                let groan = saw_blep(self.phase, f * dt) * 0.7;
                let crystal = (self.phase2 * TAU).sin() * 0.45 * (1.0 - u);
                fast_tanh((groan + crystal + noise * 0.4) * 1.7) * env
            }
            SfxKind::MorphShift => {
                // Bio-nanoborg servo squelch sweep
                let f = 180.0 + 680.0 * (u * std::f32::consts::PI).sin();
                self.phase = (self.phase + f * dt).fract();
                self.phase2 = (self.phase2 + f * 1.505 * dt).fract();
                let s = saw_blep(self.phase, f * dt) * 0.55 + pulse_blep(self.phase2, f * 1.5 * dt, 0.25) * 0.45;
                fast_tanh(s * 1.6) * env
            }
            SfxKind::BoxingPunch => {
                // Visceral nanoborg melee impact
                let f = 190.0 * (1.0 - u).powi(3) + 46.0;
                self.phase = (self.phase + f * dt).fract();
                let thud = (self.phase * TAU).sin() * 1.25;
                let snap = noise * (1.0 - u).powi(4) * 1.1;
                fast_tanh((thud + snap) * 2.2) * env
            }
            SfxKind::MemeticPulse => {
                // Patricia Trie shimmering fractal triad arpeggio
                let notes = [587.33, 739.99, 880.0, 1174.66];
                let idx = ((t * 18.0) as usize) % notes.len();
                let f = notes[idx];
                self.phase = (self.phase + f * dt).fract();
                self.phase2 = (self.phase2 + f * 2.003 * dt).fract();
                ((self.phase * TAU).sin() * 0.65 + (self.phase2 * TAU).sin() * 0.35) * env
            }
            SfxKind::BossRoar => {
                // Massive detuned darksynth horror horn
                let f = 73.42 * (1.0 - u * 0.16);
                self.phase = (self.phase + f * dt).fract();
                self.phase2 = (self.phase2 + f * 1.012 * dt).fract();
                let s = saw_blep(self.phase, f * dt) + saw_blep(self.phase2, f * 1.012 * dt);
                let attack = (u * 8.0).min(1.0);
                fast_tanh(s * 1.45) * attack * (1.0 - u * 0.85)
            }
            SfxKind::Afterburner => {
                let f = 90.0 + 180.0 * u;
                self.phase = (self.phase + f * dt).fract();
                (saw_blep(self.phase, f * dt) * 0.35 + noise * 0.65) * env
            }
            SfxKind::UiSelect => {
                let f = if u < 0.45 { 587.33 } else { 880.0 };
                self.phase = (self.phase + f * dt).fract();
                pulse_blep(self.phase, f * dt, 0.35) * 0.6 * env
            }
            SfxKind::VictoryFanfare => {
                // Triumphant 80s darksynth power-fifth arpeggio
                let chord = [293.66, 369.99, 440.0, 587.33, 739.99, 880.0];
                let step = ((t * 7.5) as usize).min(chord.len() - 1);
                let f = chord[step];
                self.phase = (self.phase + f * dt).fract();
                self.phase2 = (self.phase2 + f * 1.006 * dt).fract();
                let s = (saw_blep(self.phase, f * dt) + saw_blep(self.phase2, f * 1.006 * dt)) * 0.5;
                fast_tanh(s * 1.4) * env
            }
            SfxKind::DefeatDrop => {
                let f = 220.0 * (1.0 - u * 0.72);
                self.phase = (self.phase + f * dt).fract();
                let s = saw_blep(self.phase, f * dt);
                fast_tanh((s * 0.8 + noise * 0.25) * 1.6) * env
            }
        };

        self.age_s += dt;
        let out = mono * self.gain;
        let l = out * (0.5 - 0.5 * self.pan).sqrt() * 1.414;
        let r = out * (0.5 + 0.5 * self.pan).sqrt() * 1.414;
        (l, r)
    }

    fn finished(&self) -> bool {
        self.age_s >= self.dur_s
    }
}

/// Complete procedural darksynth sequencer + synthesizer + SFX mixer.
pub struct DarksynthEngine {
    pub track: SynthTrack,
    pub intensity: f32,
    pub volume: f32,
    pub muted: bool,
    step_accum: f64,
    step_index: u64,
    sample_count: u64,

    // Drum envelopes & oscillators
    kick_env: f32,
    kick_phase: f32,
    snare_env: f32,
    snare_phase: f32,
    snare_reverb: [f32; 8],
    snare_rev_idx: usize,
    hat_env: f32,
    hat_open: bool,
    tom_env: f32,
    tom_phase: f32,
    tom_freq: f32,

    // Chainsaw bass (3x detuned saw + sub + resonant SVF)
    bass_phases: [f32; 4],
    bass_freq: f32,
    bass_env: f32,
    bass_filter: SvFilter,

    // Lead synth (2x detuned saw/pulse + glide + vibrato + SVF)
    lead_phases: [f32; 2],
    lead_freq: f32,
    lead_target: f32,
    lead_env: f32,
    lead_filter: SvFilter,

    // Poly brass / gothic organ / Juno pad (4-voice chord)
    pad_phases: [f32; 8],
    pad_notes: [f32; 4],
    pad_env: f32,
    pad_filter_l: SvFilter,
    pad_filter_r: SvFilter,

    // Retro-wave 16th arpeggiator
    arp_phase: f32,
    arp_freq: f32,
    arp_env: f32,
    arp_filter: SvFilter,

    // Master FX & telemetry
    delay: StereoDelay,
    rng: NoiseRng,
    sfx: Vec<SfxVoice>,
    band_accum: [f32; 16],
    band_smoothed: [f32; 16],
}

impl DarksynthEngine {
    pub fn new(track: SynthTrack) -> Self {
        Self {
            track,
            intensity: 0.55,
            volume: 0.72,
            muted: false,
            step_accum: 0.0,
            step_index: 0,
            sample_count: 0,
            kick_env: 0.0,
            kick_phase: 0.0,
            snare_env: 0.0,
            snare_phase: 0.0,
            snare_reverb: [0.0; 8],
            snare_rev_idx: 0,
            hat_env: 0.0,
            hat_open: false,
            tom_env: 0.0,
            tom_phase: 0.0,
            tom_freq: 140.0,
            bass_phases: [0.0; 4],
            bass_freq: midi_to_hz(38.0),
            bass_env: 0.0,
            bass_filter: SvFilter::default(),
            lead_phases: [0.0; 2],
            lead_freq: midi_to_hz(62.0),
            lead_target: midi_to_hz(62.0),
            lead_env: 0.0,
            lead_filter: SvFilter::default(),
            pad_phases: [0.0; 8],
            pad_notes: [50.0, 53.0, 57.0, 62.0],
            pad_env: 0.0,
            pad_filter_l: SvFilter::default(),
            pad_filter_r: SvFilter::default(),
            arp_phase: 0.0,
            arp_freq: midi_to_hz(69.0),
            arp_env: 0.0,
            arp_filter: SvFilter::default(),
            delay: StereoDelay::new(13_800, 9_200),
            rng: NoiseRng::new(0xB119_47ED),
            sfx: Vec::with_capacity(MAX_SFX),
            band_accum: [0.0; 16],
            band_smoothed: [0.0; 16],
        }
    }

    pub fn set_track(&mut self, track: SynthTrack) {
        if self.track != track {
            self.track = track;
            // Keep groove tight when swapping tracks dynamically.
            self.step_index = 0;
            self.step_accum = 0.0;
        }
    }

    pub fn trigger_sfx(&mut self, kind: SfxKind, pan: f32) {
        if self.sfx.len() >= MAX_SFX {
            self.sfx.remove(0);
        }
        self.sfx.push(SfxVoice::new(kind, pan));
    }

    /// Trigger one 16th-note step in the current darksynth composition.
    fn trigger_step(&mut self, step: u64) {
        let s16 = (step % 16) as usize;
        let bar = ((step / 16) % 16) as usize;
        let section_b = bar >= 8;
        let climax = bar >= 12 || self.intensity > 0.72;
        let fill_bar = bar % 4 == 3;

        match self.track {
            SynthTrack::RunSallyRun => {
                // 142 BPM D-Minor / Phrygian Carpenter Brut chase anthem!
                // Progression: Dm | Dm | Bb | A7/C# (4-bar cycle, 16-bar arc)
                let chord_roots: [f32; 4] = [38.0, 38.0, 34.0, 33.0];
                let root = chord_roots[bar % 4];

                // 4-on-the-floor pounding kick + syncopated drive
                if s16 % 4 == 0 || (climax && s16 == 14) {
                    self.kick_env = 1.0;
                    self.kick_phase = 0.0;
                }
                // Huge gated-reverb 80s snare on 2 & 4 (+ dramatic fill on bar 4)
                if s16 == 4 || s16 == 12 || (fill_bar && matches!(s16, 14 | 15)) {
                    self.snare_env = if s16 == 14 { 0.75 } else { 1.0 };
                    self.snare_phase = 0.0;
                }
                // Driving 16th hi-hats with offbeat open sizzle
                self.hat_env = if s16 % 4 == 2 {
                    self.hat_open = true;
                    0.95
                } else {
                    self.hat_open = false;
                    if s16 % 2 == 0 { 0.42 } else { 0.65 }
                };
                // Synth tom cascade on bar 4 / 8 / 12 / 16
                if fill_bar && s16 >= 12 {
                    self.tom_env = 0.85;
                    self.tom_phase = 0.0;
                    self.tom_freq = [220.0, 175.0, 140.0, 105.0][s16 - 12];
                }

                // Relentless 16th-note octave chainsaw bassline (signature darksynth gallop!)
                let bass_oct = if s16 % 2 == 1 { 12.0 } else { 0.0 };
                let phrygian_turn = if bar % 4 == 3 && s16 >= 12 {
                    [1.0, 12.0, 0.0, 10.0][s16 - 12]
                } else if s16 == 15 {
                    3.0
                } else {
                    bass_oct
                };
                self.bass_freq = midi_to_hz(root + phrygian_turn);
                self.bass_env = if s16 % 4 == 0 { 1.0 } else { 0.82 };

                // Horror brass / synth stabs on bar downbeats & syncopations
                if s16 == 0 || (section_b && s16 == 6) || (climax && s16 == 10) {
                    self.pad_notes = match bar % 4 {
                        0 | 1 => [50.0, 53.0, 57.0, 62.0], // Dm
                        2 => [46.0, 50.0, 53.0, 58.0],     // Bb
                        _ => [45.0, 49.0, 52.0, 57.0],     // A7 Phrygian tension
                    };
                    self.pad_env = if s16 == 0 { 0.92 } else { 0.68 };
                }

                // Screaming darksynth lead melody (urgent horror-chase motif)
                let lead_pat: [Option<f32>; 16] = if !section_b {
                    [
                        Some(74.0), None, Some(74.0), Some(75.0),
                        Some(74.0), None, Some(69.0), None,
                        Some(70.0), None, Some(69.0), Some(65.0),
                        Some(64.0), None, Some(69.0), None,
                    ]
                } else {
                    [
                        Some(81.0), None, Some(82.0), Some(81.0),
                        Some(77.0), None, Some(74.0), Some(75.0),
                        Some(74.0), None, Some(70.0), Some(69.0),
                        Some(73.0), Some(74.0), Some(77.0), Some(81.0),
                    ]
                };
                if let Some(note) = lead_pat[s16] {
                    if bar >= 2 || self.intensity > 0.45 {
                        let transpose = if bar % 4 == 2 { -2.0 } else { 0.0 };
                        self.lead_target = midi_to_hz(note + transpose);
                        self.lead_env = 0.95;
                    }
                }

                // 16th-note retro-wave space arpeggio
                let arp_offsets = [0.0, 3.0, 7.0, 12.0, 15.0, 12.0, 7.0, 3.0];
                let arp_note = root + 24.0 + arp_offsets[s16 % arp_offsets.len()];
                self.arp_freq = midi_to_hz(arp_note);
                self.arp_env = 0.55 + 0.35 * self.intensity;
            }

            SynthTrack::ChamberOfGuf => {
                // 134 BPM C#-Harmonic-Minor apocalyptic cathedral organ + industrial boss stomp
                let roots: [f32; 4] = [37.0, 33.0, 30.0, 32.0]; // C#, A, F#, G#
                let root = roots[bar % 4];

                if s16 % 4 == 0 || (s16 == 10 && section_b) || (climax && s16 == 14) {
                    self.kick_env = 1.0;
                    self.kick_phase = 0.0;
                }
                if s16 == 4 || s16 == 12 {
                    self.snare_env = 1.0;
                    self.snare_phase = 0.0;
                }
                self.hat_env = if s16 % 2 == 0 {
                    self.hat_open = s16 == 14;
                    0.58
                } else {
                    self.hat_open = false;
                    0.32
                };
                if fill_bar && s16 >= 13 {
                    self.tom_env = 0.9;
                    self.tom_phase = 0.0;
                    self.tom_freq = [180.0, 130.0, 92.0][s16 - 13];
                }

                // Crushing industrial dotted/octave bass
                let pat = [0.0, 0.0, 12.0, 0.0, 7.0, 0.0, 12.0, 1.0];
                self.bass_freq = midi_to_hz(root + pat[s16 % pat.len()]);
                self.bass_env = 0.95;

                // Towering Gothic Cathedral Organ chords
                if s16 == 0 || s16 == 8 {
                    self.pad_notes = match bar % 4 {
                        0 => [49.0, 52.0, 56.0, 61.0], // C#m
                        1 => [45.0, 49.0, 52.0, 57.0], // A
                        2 => [42.0, 45.0, 49.0, 54.0], // F#m
                        _ => [44.0, 48.0, 51.0, 56.0], // G# (harmonic minor V!)
                    };
                    self.pad_env = 1.0;
                }

                // Apocalyptic screaming boss brass melody
                let lead_pat: [Option<f32>; 16] = [
                    Some(73.0), None, None, Some(76.0),
                    Some(75.0), None, Some(73.0), None,
                    Some(72.0), None, Some(73.0), Some(76.0),
                    Some(80.0), None, Some(79.0), Some(76.0),
                ];
                if let Some(n) = lead_pat[s16] {
                    self.lead_target = midi_to_hz(n + if section_b { 12.0 } else { 0.0 });
                    self.lead_env = 0.92;
                }

                let arp_offsets = [0.0, 7.0, 12.0, 15.0, 16.0, 15.0, 12.0, 7.0];
                self.arp_freq = midi_to_hz(root + 24.0 + arp_offsets[s16 % arp_offsets.len()]);
                self.arp_env = 0.6;
            }

            SynthTrack::BlightedHorizon => {
                // 114 BPM D-Aeolian deep-space 2.6K retro-wave galactic map score
                let roots: [f32; 4] = [38.0, 34.0, 31.0, 33.0]; // Dm, Bb, Gm, A
                let root = roots[bar % 4];

                // Heartbeat kick + deep sparse snare
                if s16 == 0 || s16 == 8 || (section_b && s16 == 14) {
                    self.kick_env = 0.78;
                    self.kick_phase = 0.0;
                }
                if s16 == 4 || s16 == 12 {
                    self.snare_env = 0.62;
                    self.snare_phase = 0.0;
                }
                if s16 % 2 == 0 {
                    self.hat_open = s16 == 10;
                    self.hat_env = 0.34;
                }

                // Warm rolling 8th-note Juno bass pulse
                if s16 % 2 == 0 {
                    let oct = if (s16 / 2) % 2 == 1 { 12.0 } else { 0.0 };
                    self.bass_freq = midi_to_hz(root + oct);
                    self.bass_env = 0.72;
                }

                // Wide shimmering 80s space pads
                if s16 == 0 {
                    self.pad_notes = match bar % 4 {
                        0 => [50.0, 53.0, 57.0, 64.0], // Dm9
                        1 => [46.0, 50.0, 53.0, 60.0], // Bbmaj9
                        2 => [43.0, 46.0, 50.0, 57.0], // Gm9
                        _ => [45.0, 50.0, 52.0, 57.0], // Asus4
                    };
                    self.pad_env = 0.88;
                }

                // Cold distant telescope lead
                let lead_pat: [Option<f32>; 16] = [
                    Some(69.0), None, None, None,
                    Some(74.0), None, None, Some(72.0),
                    Some(69.0), None, None, None,
                    Some(65.0), None, Some(67.0), None,
                ];
                if section_b {
                    if let Some(n) = lead_pat[s16] {
                        self.lead_target = midi_to_hz(n);
                        self.lead_env = 0.62;
                    }
                }

                // Crystalline 16th starlight arpeggio
                let arp_offsets = [0.0, 7.0, 12.0, 14.0, 15.0, 14.0, 12.0, 7.0];
                self.arp_freq = midi_to_hz(root + 24.0 + arp_offsets[s16 % arp_offsets.len()]);
                self.arp_env = 0.68;
            }

            SynthTrack::MorphBoxingFunk => {
                // 138 BPM E-Dorian Carpenter Brut x Quincy Jones cosmic synth-funk!
                let roots: [f32; 4] = [40.0, 40.0, 45.0, 43.0]; // Em7 | Em7 | A9 | Gmaj7
                let root = roots[bar % 4];

                // Syncopated funk-metal kick
                if matches!(s16, 0 | 3 | 8 | 10) || (climax && s16 == 14) {
                    self.kick_env = 0.98;
                    self.kick_phase = 0.0;
                }
                if s16 == 4 || s16 == 12 || (fill_bar && s16 == 15) {
                    self.snare_env = 0.98;
                    self.snare_phase = 0.0;
                }
                self.hat_open = s16 == 6 || s16 == 14;
                self.hat_env = if s16 % 2 == 1 { 0.72 } else { 0.48 };

                // Slap-FM octave funk bassline
                let funk_pat: [Option<f32>; 16] = [
                    Some(0.0), None, Some(12.0), Some(0.0),
                    None, Some(10.0), Some(12.0), None,
                    Some(0.0), Some(3.0), Some(5.0), Some(7.0),
                    None, Some(12.0), Some(10.0), Some(7.0),
                ];
                if let Some(off) = funk_pat[s16] {
                    self.bass_freq = midi_to_hz(root + off);
                    self.bass_env = 1.0;
                }

                // Punchy Quincy brass stabs
                if matches!(s16, 0 | 6 | 11) {
                    self.pad_notes = match bar % 4 {
                        0 | 1 => [52.0, 55.0, 59.0, 62.0], // Em7
                        2 => [57.0, 61.0, 64.0, 67.0],     // A7
                        _ => [55.0, 59.0, 62.0, 66.0],     // Gmaj7
                    };
                    self.pad_env = 0.85;
                }

                // Biting electro-funk synth lead
                let lead_pat: [Option<f32>; 16] = [
                    Some(76.0), None, Some(79.0), Some(76.0),
                    None, Some(74.0), Some(71.0), None,
                    Some(74.0), Some(76.0), None, Some(79.0),
                    Some(83.0), None, Some(81.0), Some(79.0),
                ];
                if let Some(n) = lead_pat[s16] {
                    self.lead_target = midi_to_hz(n);
                    self.lead_env = 0.88;
                }

                let arp_offsets = [0.0, 3.0, 7.0, 10.0, 14.0, 10.0, 7.0, 3.0];
                self.arp_freq = midi_to_hz(root + 24.0 + arp_offsets[s16 % arp_offsets.len()]);
                self.arp_env = 0.48;
            }

            SynthTrack::BigRipEschaton => {
                // 150 BPM B-Phrygian-Dominant Planck-scale acid-darksynth frenzy!
                let roots: [f32; 4] = [35.0, 36.0, 40.0, 42.0]; // B, C, E, F#
                let root = roots[bar % 4];

                if s16 % 4 == 0 || s16 == 14 {
                    self.kick_env = 1.0;
                    self.kick_phase = 0.0;
                }
                if s16 == 4 || s16 == 12 || (fill_bar && s16 >= 13) {
                    self.snare_env = 0.96;
                    self.snare_phase = 0.0;
                }
                self.hat_open = s16 % 4 == 2;
                self.hat_env = 0.78;
                if fill_bar && s16 >= 12 {
                    self.tom_env = 0.88;
                    self.tom_phase = 0.0;
                    self.tom_freq = [260.0, 210.0, 165.0, 115.0][s16 - 12];
                }

                // Squelchy 303-style acid darksynth bass
                let acid = [0.0, 12.0, 1.0, 12.0, 7.0, 12.0, 4.0, 13.0];
                self.bass_freq = midi_to_hz(root + acid[s16 % acid.len()]);
                self.bass_env = 1.0;

                if s16 == 0 || s16 == 10 {
                    self.pad_notes = match bar % 4 {
                        0 => [47.0, 51.0, 54.0, 59.0], // B Phrygian Dom
                        1 => [48.0, 52.0, 55.0, 60.0], // C
                        2 => [52.0, 55.0, 59.0, 64.0], // Em
                        _ => [54.0, 58.0, 61.0, 66.0], // F#
                    };
                    self.pad_env = 0.85;
                }

                let lead_pat: [Option<f32>; 16] = [
                    Some(83.0), Some(84.0), Some(83.0), Some(78.0),
                    Some(79.0), None, Some(78.0), Some(75.0),
                    Some(71.0), Some(75.0), Some(78.0), Some(79.0),
                    Some(83.0), Some(84.0), Some(87.0), Some(90.0),
                ];
                if let Some(n) = lead_pat[s16] {
                    self.lead_target = midi_to_hz(n);
                    self.lead_env = 0.94;
                }

                let arp_offsets = [0.0, 1.0, 4.0, 7.0, 12.0, 13.0, 16.0, 19.0];
                self.arp_freq = midi_to_hz(root + 24.0 + arp_offsets[(s16 + bar) % arp_offsets.len()]);
                self.arp_env = 0.82;
            }
        }
    }

    #[inline]
    pub fn next_frame(&mut self) -> (f32, f32) {
        let dt = 1.0 / SR_F;
        let step_hz = (self.track.bpm() as f64 / 60.0) * 4.0; // 16th notes per sec
        let samples_per_step = SAMPLE_RATE as f64 / step_hz;

        if self.step_accum <= 0.0 {
            let s = self.step_index;
            self.trigger_step(s);
            self.step_index += 1;
            self.step_accum += samples_per_step;
        }
        self.step_accum -= 1.0;
        self.sample_count += 1;

        let noise = self.rng.next_f32();
        let inten = self.intensity.clamp(0.0, 1.0);

        // --- 1. DRUMS ---
        // Kick (punchy pitch-swept analog kick + click)
        let kick = if self.kick_env > 0.001 {
            let f = 43.0 + 135.0 * self.kick_env.powf(3.2);
            self.kick_phase = (self.kick_phase + f * dt).fract();
            let body = (self.kick_phase * TAU).sin();
            let click = if self.kick_env > 0.92 { noise * 0.45 } else { 0.0 };
            let out = fast_tanh((body * 1.45 + click) * 1.65) * self.kick_env;
            self.kick_env *= 0.99962;
            out
        } else {
            0.0
        };

        // Gated-reverb 80s snare
        let snare = if self.snare_env > 0.001 {
            let f = 148.0 + 58.0 * self.snare_env;
            self.snare_phase = (self.snare_phase + f * dt).fract();
            let body = (self.snare_phase * TAU).sin() * self.snare_env.powi(2);
            let crack = noise * self.snare_env.powf(0.85);
            let raw = body * 0.52 + crack * 0.78;
            // Short dense comb-style gated reverb
            let rev_tap = self.snare_reverb[self.snare_rev_idx];
            self.snare_reverb[self.snare_rev_idx] = raw * 0.65 + rev_tap * 0.35;
            self.snare_rev_idx = (self.snare_rev_idx + 1) % self.snare_reverb.len();
            let gate = if self.snare_env > 0.08 { 1.0 } else { self.snare_env / 0.08 };
            self.snare_env *= 0.99942;
            fast_tanh((raw + rev_tap * 0.55) * 1.5) * gate * 0.76
        } else {
            0.0
        };

        // Crisp 80s metallic hi-hat
        let hat = if self.hat_env > 0.002 {
            let decay = if self.hat_open { 0.99945 } else { 0.9982 };
            let out = noise * self.hat_env * 0.24;
            self.hat_env *= decay;
            out
        } else {
            0.0
        };

        // Synth toms
        let tom = if self.tom_env > 0.002 {
            let f = self.tom_freq * (0.65 + 0.55 * self.tom_env);
            self.tom_phase = (self.tom_phase + f * dt).fract();
            let out = (self.tom_phase * TAU).sin() * self.tom_env * 0.52;
            self.tom_env *= 0.9995;
            out
        } else {
            0.0
        };

        // Sidechain pump driven by the kick!
        let sidechain = 1.0 - 0.44 * self.kick_env.powf(0.8);

        // --- 2. CHAINSAW SUPERSAW DARKSYNTH BASS ---
        let bass_detunes = [1.0_f32, 1.0042, 0.9958, 0.5];
        let mut bass_sum = 0.0_f32;
        for (i, &ratio) in bass_detunes.iter().enumerate() {
            let f = self.bass_freq * ratio;
            let inc = f * dt;
            self.bass_phases[i] = (self.bass_phases[i] + inc).fract();
            bass_sum += if i == 3 {
                (self.bass_phases[i] * TAU).sin() * 0.65
            } else {
                saw_blep(self.bass_phases[i], inc) * 0.42
            };
        }
        let bass_cut = 160.0 + (2100.0 + 1800.0 * inten) * self.bass_env.powf(1.9);
        let bass_res = if self.track == SynthTrack::BigRipEschaton { 0.68 } else { 0.42 };
        let (bass_lp, _, _) = self.bass_filter.step(bass_sum, bass_cut, bass_res);
        let bass_drive = 1.7 + 1.3 * inten;
        let bass = fast_tanh(bass_lp * bass_drive) * (0.36 + 0.14 * self.bass_env) * sidechain;
        self.bass_env *= 0.99915;

        // --- 3. HORROR BRASS / GOTHIC ORGAN / JUNO PADS (STEREO) ---
        let mut pad_l = 0.0_f32;
        let mut pad_r = 0.0_f32;
        for v in 0..4 {
            let f = midi_to_hz(self.pad_notes[v]);
            let inc_l = f * 0.9968 * dt;
            let inc_r = f * 1.0032 * dt;
            self.pad_phases[v * 2] = (self.pad_phases[v * 2] + inc_l).fract();
            self.pad_phases[v * 2 + 1] = (self.pad_phases[v * 2 + 1] + inc_r).fract();
            let s_l = saw_blep(self.pad_phases[v * 2], inc_l)
                + 0.45 * pulse_blep(self.pad_phases[v * 2], inc_l, 0.32);
            let s_r = saw_blep(self.pad_phases[v * 2 + 1], inc_r)
                + 0.45 * pulse_blep(self.pad_phases[v * 2 + 1], inc_r, 0.68);
            pad_l += s_l * 0.16;
            pad_r += s_r * 0.16;
        }
        let pad_cut = 480.0 + (2200.0 + 1600.0 * inten) * self.pad_env.powf(1.2);
        let (pl, _, _) = self.pad_filter_l.step(pad_l, pad_cut, 0.25);
        let (pr, _, _) = self.pad_filter_r.step(pad_r, pad_cut, 0.25);
        let pad_gain = 0.27 * self.pad_env * sidechain;
        self.pad_env *= if self.track == SynthTrack::BlightedHorizon { 0.99993 } else { 0.99978 };

        // --- 4. SCREAMING DARKSYNTH LEAD ---
        // Portamento glide + 5.5 Hz analog vibrato
        self.lead_freq += (self.lead_target - self.lead_freq) * 0.0045;
        let vib = 1.0 + 0.0065 * ((self.sample_count as f32 * dt * 5.5) * TAU).sin();
        let lf0 = self.lead_freq * vib;
        let lf1 = lf0 * 1.0055;
        self.lead_phases[0] = (self.lead_phases[0] + lf0 * dt).fract();
        self.lead_phases[1] = (self.lead_phases[1] + lf1 * dt).fract();
        let lead_raw = saw_blep(self.lead_phases[0], lf0 * dt) * 0.6
            + pulse_blep(self.lead_phases[1], lf1 * dt, 0.28) * 0.5;
        let lead_cut = 900.0 + 4200.0 * self.lead_env * (0.55 + 0.45 * inten);
        let (lead_lp, _, _) = self.lead_filter.step(lead_raw, lead_cut, 0.45);
        let lead = fast_tanh(lead_lp * 1.9) * self.lead_env * (0.14 + 0.14 * inten);
        self.lead_env *= 0.99968;

        // --- 5. RETRO-WAVE 16TH ARPEGGIATOR ---
        let arp_inc = self.arp_freq * dt;
        self.arp_phase = (self.arp_phase + arp_inc).fract();
        let arp_raw = pulse_blep(self.arp_phase, arp_inc, 0.25);
        let (arp_lp, _, _) = self.arp_filter.step(arp_raw, 1200.0 + 3000.0 * self.arp_env, 0.32);
        let arp = arp_lp * self.arp_env * 0.15 * sidechain;
        let arp_pan = ((self.step_index as f32) * 0.7).sin() * 0.45;
        self.arp_env *= 0.9991;

        // Stereo ping-pong delay on lead + arp
        let wet_in_l = lead * 0.85 + arp * (0.5 - arp_pan);
        let wet_in_r = lead * 0.85 + arp * (0.5 + arp_pan);
        let (fx_l, fx_r) = self.delay.process(wet_in_l, wet_in_r, 0.34, 0.38);

        // --- 6. LIVE ARCADE SFX BUS ---
        let mut sfx_l = 0.0_f32;
        let mut sfx_r = 0.0_f32;
        for v in &mut self.sfx {
            let (sl, sr) = v.sample(&mut self.rng);
            sfx_l += sl;
            sfx_r += sr;
        }
        self.sfx.retain(|v| !v.finished());

        // --- 7. MASTER STEREO MIX & ANALOG TAPE LIMITER ---
        let drums_l = kick * 0.72 + snare * 0.62 + hat * 0.42 + tom * 0.55;
        let drums_r = kick * 0.72 + snare * 0.64 + hat * 0.54 + tom * 0.45;

        let music_l = drums_l + bass + pl * pad_gain + fx_l;
        let music_r = drums_r + bass + pr * pad_gain + fx_r;

        let master = if self.muted { 0.0 } else { self.volume.clamp(0.0, 1.0) };
        let out_l = fast_tanh((music_l * 0.78 + sfx_l * 0.95) * 1.12) * master;
        let out_r = fast_tanh((music_r * 0.78 + sfx_r * 0.95) * 1.12) * master;

        // Accumulate musical band activity for live 16-bar neon equalizer HUD.
        let kick_b = kick.abs();
        let bass_b = bass.abs();
        let pad_b = (pl.abs() + pr.abs()) * pad_gain;
        let snare_b = snare.abs();
        let lead_b = lead.abs();
        let arp_b = arp.abs();
        let hat_b = hat.abs();
        let sfx_b = (sfx_l.abs() + sfx_r.abs()) * 0.5;
        let bands = [
            kick_b * 1.35,
            kick_b * 1.1 + bass_b * 0.5,
            bass_b * 1.4,
            bass_b * 1.2 + tom.abs(),
            bass_b * 0.8 + pad_b * 1.4,
            pad_b * 1.8 + snare_b * 0.4,
            pad_b * 1.5 + snare_b * 0.8,
            snare_b * 1.4 + lead_b * 0.6,
            lead_b * 1.6 + snare_b * 0.7,
            lead_b * 1.9 + sfx_b * 0.5,
            lead_b * 1.5 + arp_b * 1.4,
            arp_b * 2.1 + sfx_b * 0.6,
            arp_b * 1.8 + hat_b * 1.2,
            hat_b * 2.2 + snare_b * 0.6,
            hat_b * 2.4 + sfx_b * 0.7,
            (hat_b + arp_b + sfx_b) * 1.5,
        ];
        for i in 0..16 {
            self.band_accum[i] = self.band_accum[i].max(bands[i]);
        }

        (out_l, out_r)
    }

    pub fn render_block_i16(&mut self, out: &mut [i16]) -> AudioTelemetry {
        self.band_accum = [0.0; 16];
        for pair in out.chunks_exact_mut(2) {
            let (l, r) = self.next_frame();
            pair[0] = (l.clamp(-0.99, 0.99) * i16::MAX as f32) as i16;
            pair[1] = (r.clamp(-0.99, 0.99) * i16::MAX as f32) as i16;
        }
        for i in 0..16 {
            let target = self.band_accum[i].clamp(0.0, 1.0);
            if target > self.band_smoothed[i] {
                self.band_smoothed[i] = self.band_smoothed[i] * 0.35 + target * 0.65;
            } else {
                self.band_smoothed[i] = self.band_smoothed[i] * 0.82 + target * 0.18;
            }
        }
        self.telemetry(false)
    }

    pub fn telemetry(&self, hardware_active: bool) -> AudioTelemetry {
        let beats = self.step_index as f32 * 0.25;
        let step_hz = (self.track.bpm() as f64 / 60.0) * 4.0;
        let samples_per_step = SAMPLE_RATE as f64 / step_hz;
        let frac = (1.0 - (self.step_accum / samples_per_step).clamp(0.0, 1.0)) as f32;
        let beat_phase = ((self.step_index % 4) as f32 + frac) * 0.25;
        AudioTelemetry {
            track: self.track,
            bpm: self.track.bpm(),
            beat_phase: beat_phase.clamp(0.0, 1.0),
            bar_index: (beats / 4.0) as u32,
            kick_env: self.kick_env,
            snare_env: self.snare_env,
            bass_env: self.bass_env,
            intensity: self.intensity,
            muted: self.muted,
            volume: self.volume,
            hardware_active,
            bars: self.band_smoothed,
        }
    }
}

/// Encode a procedural darksynth track directly into standard 44.1 kHz 16-bit stereo WAV bytes.
pub fn render_wav_bytes(track: SynthTrack, duration_s: f32, intensity: f32) -> Vec<u8> {
    let frames = ((duration_s.clamp(0.1, 120.0)) * SR_F) as usize;
    let mut engine = DarksynthEngine::new(track);
    engine.intensity = intensity.clamp(0.0, 1.0);
    engine.volume = 0.82;

    let data_bytes = (frames * 4) as u32;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // PCM header size
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    wav.extend_from_slice(&2u16.to_le_bytes()); // stereo
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 4).to_le_bytes()); // byte rate
    wav.extend_from_slice(&4u16.to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());

    let fade_frames = (SAMPLE_RATE as usize / 2).min(frames / 6).max(1);
    for f in 0..frames {
        let (mut l, mut r) = engine.next_frame();
        if f + fade_frames > frames {
            let fade = (frames - f) as f32 / fade_frames as f32;
            l *= fade;
            r *= fade;
        }
        let li = (l.clamp(-0.99, 0.99) * i16::MAX as f32) as i16;
        let ri = (r.clamp(-0.99, 0.99) * i16::MAX as f32) as i16;
        wav.extend_from_slice(&li.to_le_bytes());
        wav.extend_from_slice(&ri.to_le_bytes());
    }
    wav
}

/// Export all 5 original darksynth tracks as playable WAV files to `dir`.
pub fn export_ost_dir(dir: &Path, duration_s: f32) -> std::io::Result<Vec<String>> {
    std::fs::create_dir_all(dir)?;
    let mut written = Vec::new();
    for track in SynthTrack::ALL {
        let intensity = match track {
            SynthTrack::BlightedHorizon => 0.45,
            SynthTrack::RunSallyRun => 0.85,
            SynthTrack::ChamberOfGuf => 0.88,
            SynthTrack::MorphBoxingFunk => 0.78,
            SynthTrack::BigRipEschaton => 0.95,
        };
        let bytes = render_wav_bytes(track, duration_s, intensity);
        let path = dir.join(format!("{}.wav", track.file_stem()));
        std::fs::write(&path, bytes)?;
        written.push(path.display().to_string());
    }
    Ok(written)
}

/// Thread-safe handle driving live darksynth music & SFX from the Macroquad loop.
struct SharedAudio {
    engine: DarksynthEngine,
    telemetry: AudioTelemetry,
    hardware_active: bool,
}

pub struct LiveAudioHandle {
    shared: Arc<Mutex<SharedAudio>>,
    stop: Arc<AtomicBool>,
    manual_track_override: bool,
    #[cfg(target_os = "windows")]
    thread: Option<std::thread::JoinHandle<()>>,
}

impl LiveAudioHandle {
    pub fn start(enable_hardware: bool, initial_track: SynthTrack) -> Self {
        let engine = DarksynthEngine::new(initial_track);
        let telemetry = engine.telemetry(false);
        let shared = Arc::new(Mutex::new(SharedAudio {
            engine,
            telemetry,
            hardware_active: false,
        }));
        let stop = Arc::new(AtomicBool::new(false));

        #[cfg(target_os = "windows")]
        let thread = if enable_hardware {
            let s = Arc::clone(&shared);
            let flag = Arc::clone(&stop);
            Some(std::thread::spawn(move || {
                winmm_backend::run_audio_loop(s, flag);
            }))
        } else {
            None
        };
        #[cfg(not(target_os = "windows"))]
        let _ = enable_hardware;

        Self {
            shared,
            stop,
            manual_track_override: false,
            #[cfg(target_os = "windows")]
            thread,
        }
    }

    /// Update desired context track & combat intensity (ignored if user manually pinned a track via F7).
    pub fn update_context(&mut self, track: SynthTrack, intensity: f32, dt_s: f64) {
        if let Ok(mut guard) = self.shared.lock() {
            if !self.manual_track_override {
                guard.engine.set_track(track);
            }
            guard.engine.intensity = intensity.clamp(0.0, 1.0);
            // If no hardware stream is pumping the DSP (headless / non-Windows),
            // advance the beat clock deterministically so beat-synced visuals still pulse!
            if !guard.hardware_active {
                let frames = ((dt_s.clamp(0.0, 0.05) * SAMPLE_RATE as f64) as usize).clamp(64, 2205);
                let mut scratch = vec![0i16; frames * 2];
                let mut t = guard.engine.render_block_i16(&mut scratch);
                t.hardware_active = false;
                guard.telemetry = t;
            }
        }
    }

    pub fn cycle_track_manual(&mut self) -> SynthTrack {
        self.manual_track_override = true;
        if let Ok(mut guard) = self.shared.lock() {
            let next = guard.engine.track.next();
            guard.engine.set_track(next);
            guard.engine.trigger_sfx(SfxKind::UiSelect, 0.0);
            guard.telemetry.track = next;
            guard.telemetry.bpm = next.bpm();
            return next;
        }
        SynthTrack::RunSallyRun
    }

    pub fn toggle_mute(&self) -> bool {
        if let Ok(mut guard) = self.shared.lock() {
            guard.engine.muted = !guard.engine.muted;
            guard.telemetry.muted = guard.engine.muted;
            return guard.engine.muted;
        }
        false
    }

    pub fn adjust_volume(&self, delta: f32) -> f32 {
        if let Ok(mut guard) = self.shared.lock() {
            guard.engine.volume = (guard.engine.volume + delta).clamp(0.0, 1.0);
            guard.telemetry.volume = guard.engine.volume;
            return guard.engine.volume;
        }
        0.72
    }

    pub fn play_sfx(&self, kind: SfxKind, pan: f32) {
        if let Ok(mut guard) = self.shared.lock() {
            guard.engine.trigger_sfx(kind, pan);
        }
    }

    pub fn telemetry(&self) -> AudioTelemetry {
        self.shared
            .lock()
            .map(|g| g.telemetry)
            .unwrap_or_default()
    }
}

impl Drop for LiveAudioHandle {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        #[cfg(target_os = "windows")]
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(target_os = "windows")]
mod winmm_backend {
    use super::{SharedAudio, BUFFER_FRAMES, SAMPLE_RATE};
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    type HWaveOut = *mut c_void;
    const WAVE_MAPPER: u32 = u32::MAX;
    const WAVE_FORMAT_PCM: u16 = 1;
    const WHDR_DONE: u32 = 0x0000_0001;

    #[repr(C)]
    struct WaveFormatEx {
        w_format_tag: u16,
        n_channels: u16,
        n_samples_per_sec: u32,
        n_avg_bytes_per_sec: u32,
        n_block_align: u16,
        w_bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        lp_data: *mut u8,
        dw_buffer_length: u32,
        dw_bytes_recorded: u32,
        dw_user: usize,
        dw_flags: u32,
        dw_loops: u32,
        lp_next: *mut WaveHdr,
        reserved: usize,
    }

    #[link(name = "winmm")]
    extern "system" {
        fn waveOutOpen(
            phwo: *mut HWaveOut,
            u_device_id: u32,
            pwfx: *const WaveFormatEx,
            dw_callback: usize,
            dw_instance: usize,
            fdw_open: u32,
        ) -> u32;
        fn waveOutPrepareHeader(hwo: HWaveOut, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutWrite(hwo: HWaveOut, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutUnprepareHeader(hwo: HWaveOut, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutReset(hwo: HWaveOut) -> u32;
        fn waveOutClose(hwo: HWaveOut) -> u32;
    }

    pub fn run_audio_loop(shared: Arc<Mutex<SharedAudio>>, stop: Arc<AtomicBool>) {
        let fmt = WaveFormatEx {
            w_format_tag: WAVE_FORMAT_PCM,
            n_channels: 2,
            n_samples_per_sec: SAMPLE_RATE,
            n_avg_bytes_per_sec: SAMPLE_RATE * 4,
            n_block_align: 4,
            w_bits_per_sample: 16,
            cb_size: 0,
        };
        let mut hwo: HWaveOut = std::ptr::null_mut();
        let rc = unsafe { waveOutOpen(&mut hwo, WAVE_MAPPER, &fmt, 0, 0, 0) };
        if rc != 0 || hwo.is_null() {
            // No audio device (e.g. headless runner); stay cleanly silent.
            return;
        }
        if let Ok(mut guard) = shared.lock() {
            guard.hardware_active = true;
            guard.telemetry.hardware_active = true;
        }

        const NUM_BUFS: usize = 3;
        let mut buffers: Vec<Vec<i16>> = (0..NUM_BUFS)
            .map(|_| vec![0i16; BUFFER_FRAMES * 2])
            .collect();
        let mut headers: Vec<WaveHdr> = buffers
            .iter_mut()
            .map(|buf| WaveHdr {
                lp_data: buf.as_mut_ptr() as *mut u8,
                dw_buffer_length: (buf.len() * 2) as u32,
                dw_bytes_recorded: 0,
                dw_user: 0,
                dw_flags: 0,
                dw_loops: 0,
                lp_next: std::ptr::null_mut(),
                reserved: 0,
            })
            .collect();

        let hdr_size = std::mem::size_of::<WaveHdr>() as u32;
        for i in 0..NUM_BUFS {
            if let Ok(mut guard) = shared.lock() {
                let mut t = guard.engine.render_block_i16(&mut buffers[i]);
                t.hardware_active = true;
                guard.telemetry = t;
            }
            unsafe {
                waveOutPrepareHeader(hwo, &mut headers[i], hdr_size);
                waveOutWrite(hwo, &mut headers[i], hdr_size);
            }
        }

        while !stop.load(Ordering::Relaxed) {
            let mut refilled = false;
            for i in 0..NUM_BUFS {
                if (headers[i].dw_flags & WHDR_DONE) != 0 {
                    unsafe {
                        waveOutUnprepareHeader(hwo, &mut headers[i], hdr_size);
                    }
                    if let Ok(mut guard) = shared.lock() {
                        let mut t = guard.engine.render_block_i16(&mut buffers[i]);
                        t.hardware_active = true;
                        guard.telemetry = t;
                    }
                    headers[i].dw_flags = 0;
                    unsafe {
                        waveOutPrepareHeader(hwo, &mut headers[i], hdr_size);
                        waveOutWrite(hwo, &mut headers[i], hdr_size);
                    }
                    refilled = true;
                }
            }
            if !refilled {
                std::thread::sleep(Duration::from_millis(5));
            }
        }

        unsafe {
            waveOutReset(hwo);
            for hdr in &mut headers {
                waveOutUnprepareHeader(hwo, hdr, hdr_size);
            }
            waveOutClose(hwo);
        }
        if let Ok(mut guard) = shared.lock() {
            guard.hardware_active = false;
            guard.telemetry.hardware_active = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_five_darksynth_tracks_render_non_silent_unclipped_stereo() {
        for track in SynthTrack::ALL {
            let mut eng = DarksynthEngine::new(track);
            eng.intensity = 0.85;
            let mut buf = vec![0i16; 8192];
            let mut peak = 0i32;
            let mut energy_sum = 0.0_f64;
            for _ in 0..8 {
                let _t = eng.render_block_i16(&mut buf);
                for &s in &buf {
                    let a = (s as i32).abs();
                    peak = peak.max(a);
                    energy_sum += (s as f64 / i16::MAX as f64).powi(2);
                }
            }
            let rms = (energy_sum / (8.0 * buf.len() as f64)).sqrt();
            assert!(rms > 0.05, "{track:?} RMS too quiet: {rms}");
            assert!(peak <= i16::MAX as i32, "{track:?} clipped");
            assert!(peak > 5000, "{track:?} peak too small: {peak}");
        }
    }

    #[test]
    fn sfx_triggers_mix_cleanly_and_terminate() {
        let mut eng = DarksynthEngine::new(SynthTrack::RunSallyRun);
        eng.muted = false;
        for kind in [
            SfxKind::RkmFire,
            SfxKind::SiegeFire,
            SfxKind::HawkingPop,
            SfxKind::BoxingPunch,
            SfxKind::MemeticPulse,
            SfxKind::BossRoar,
        ] {
            eng.trigger_sfx(kind, 0.25);
        }
        let mut buf = vec![0i16; 4096];
        for _ in 0..35 {
            eng.render_block_i16(&mut buf);
        }
        assert!(eng.sfx.is_empty(), "all transient SFX should decay cleanly");
    }

    #[test]
    fn wav_export_produces_valid_pcm_riff_header() {
        let bytes = render_wav_bytes(SynthTrack::RunSallyRun, 0.5, 0.9);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(&bytes[12..16], b"fmt ");
        assert_eq!(&bytes[36..40], b"data");
        assert!(bytes.len() > 44 + 40_000);
    }

    #[test]
    fn beat_telemetry_advances_and_populates_spectrum() {
        let mut handle = LiveAudioHandle::start(false, SynthTrack::RunSallyRun);
        for _ in 0..20 {
            handle.update_context(SynthTrack::RunSallyRun, 0.9, 1.0 / 60.0);
        }
        let t = handle.telemetry();
        assert_eq!(t.track, SynthTrack::RunSallyRun);
        assert!((t.bpm - 142.0).abs() < 1e-3);
        assert!(t.bars.iter().any(|&b| b > 0.05), "EQ bars must react to beats");
    }
}
