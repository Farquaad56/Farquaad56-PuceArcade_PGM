//! Horloge du projet (ADR-001) : 1 tick = 1/105,84 GHz.
//! spec: docs/spec/00 §Horloges

pub type Tick = u64;

/// Fréquence de base du système en ticks par seconde.
pub const TICKS_PER_SECOND: u64 = 105_840_000_000;

/// Ticks par cycle CPU 68000 (20 MHz). spec: docs/spec/00 §Horloges
pub const TICKS_PER_68K: u64 = 5_292;

/// Ticks par cycle Z80 (8,4672 MHz). spec: docs/spec/00 §Horloges
pub const TICKS_PER_Z80: u64 = 12_500;

/// Ticks par cycle ICS2115 (33,8688 MHz). spec: docs/spec/00 §Horloges
pub const TICKS_PER_ICS: u64 = 3_125;

/// Ticks par pixel clock (10 MHz). spec: docs/spec/00 §Horloges
pub const TICKS_PER_PIXEL: u64 = 10_584;

/// Pixels par ligne (visibles + blank). spec: docs/spec/00 §Trame
pub const PIXELS_PER_LINE: u64 = 640;

/// Lignes par trame (visibles + vblank). spec: docs/spec/00 §Trame
pub const LINES_PER_FRAME: u64 = 264;

/// Ticks par ligne. spec: docs/spec/00 §Trame
pub const TICKS_PER_LINE: u64 = 6_773_760;

/// Ticks par trame complète. spec: docs/spec/00 §Trame
pub const TICKS_PER_FRAME: u64 = 1_788_272_640;

/// Ligne de début du vblank (première ligne invisible). spec: docs/spec/00 §Trame
pub const VBLANK_START_LINE: u64 = 224;

/// Ticks au début du vblank. spec: docs/spec/00 §Trame
pub const TICKS_VBLANK_START: u64 = 1_517_322_240;

/// Horloges ICS par échantillon audio (32 voix). spec: docs/spec/00 §Son
pub const ICS_CLOCKS_PER_SAMPLE_32: u64 = 1_024;

/// Ticks par échantillon audio de sortie. spec: docs/spec/00 §Son
pub const TICKS_PER_AUDIO_SAMPLE: u64 = 3_200_000;

/// Fréquence d'échantillonnage audio de sortie (Hz). spec: docs/spec/00 §Son
pub const AUDIO_HZ: u32 = 33_075;

/// Ticks par seconde RTC. spec: docs/spec/00 §Horloges
pub const TICKS_PER_RTC_SECOND: u64 = TICKS_PER_SECOND;

/// Fréquence de trame (Hz). spec: docs/spec/00 §Trame
pub const FRAME_HZ: f64 = 105_840_000_000.0 / 1_788_272_640.0;
