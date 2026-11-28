// license:BSD-3-Clause
// copyright-holders:Alex Marshall, nimitz, austere
// Ported from MAME 0.287 sound/ics2115.cpp (device_start tables l.64-107) and
// ics2115.h (structures l.37-165), device_reset l.150-189

use std::sync::Arc;

/// Volume table: 4096 entries, derived from patent 5809466
#[derive(Clone, Debug)]
pub struct Tables {
    pub ulaw: Vec<i16>,   // 256 entries
    pub volume: Vec<u16>, // 4096 entries
    pub panlaw: Vec<u16>, // 256 entries
}

impl Tables {
    /// Build lookup tables (port of device_start l.82-107)
    pub fn new() -> Self {
        let volume_bits = 15;
        const PAN_LEVEL: i32 = 16;

        // Volume table: austere's formula from patent 5809466
        let mut volume = Vec::with_capacity(4096);
        for i in 0..4096 {
            let val = ((0x100 | (i & 0xff)) << (volume_bits - 9)) >> (15 - (i >> 8));
            volume.push(val as u16);
        }

        // U-law table: MIL-STD-188-113
        let mut ulaw = Vec::with_capacity(256);
        let lut_initial = 33 << 2;
        let mut lut = [0u16; 8];
        for (i, slot) in lut.iter_mut().enumerate() {
            *slot = (lut_initial << i) - lut_initial;
        }

        // Pan law table: log2(256*128) = 15 for -3db + 1
        let mut panlaw = Vec::with_capacity(256);
        for i in 0u8..=255 {
            let inv: u8 = !i;
            let exponent = (inv >> 4) & 0x07;
            let mantissa = inv & 0x0f;
            let value = lut[exponent as usize] + (((mantissa as u32) << (exponent + 3)) as u16);
            if i & 0x80 != 0 {
                ulaw.push(-(value as i16));
            } else {
                ulaw.push(value as i16);
            }
            // panlaw[i] = PAN_LEVEL - log2(i), with special case for i=0
            let clz = (i as u32).leading_zeros();
            if i == 0 {
                panlaw.push(0xfff);
            } else {
                panlaw.push((PAN_LEVEL - (31 - clz) as i32) as u16);
            }
        }

        Tables {
            ulaw,
            volume,
            panlaw,
        }
    }
}

impl Default for Tables {
    fn default() -> Self {
        Self::new()
    }
}

/// Oscillator state for one voice
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Osc {
    pub left: i32,
    pub acc: u32,
    pub start: u32,
    pub end: u32,
    pub fc: u16,
    pub ctl: u8,
    pub saddr: u8,
}

/// Volume envelope state for one voice
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Vol {
    pub left: i32,
    pub add: u32,
    pub start: u32,
    pub end: u32,
    pub acc: u32,
    pub regacc: u16,
    pub incr: u8,
    pub pan: u8,
    pub mode: u8,
}

/// Bitfield flags (osc_conf or vol_ctrl)
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Flags(pub u8);

impl Flags {
    /// Read bit n (0 = first declared field in C++)
    pub fn bit(&self, n: usize) -> bool {
        (self.0 >> n) & 1 != 0
    }

    /// Set bit n to value v
    pub fn set_bit(&mut self, n: usize, v: bool) {
        if v {
            self.0 |= 1 << n;
        } else {
            self.0 &= !(1 << n);
        }
    }

    /// Set entire byte value
    pub fn set_value(&mut self, v: u8) {
        self.0 = v;
    }

    /// Get entire byte value
    pub fn value(&self) -> u8 {
        self.0
    }
}

/// One voice channel (32 total on ICS2115)
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Voice {
    pub osc: Osc,
    pub vol: Vol,
    pub osc_conf: Flags, // bit 0=ulaw, 1=stop, 2=eightbit, 3=loop, 4=loop_bidir, 5=irq, 6=invert, 7=irq_pending
    pub vol_ctrl: Flags, // bit 0=done, 1=stop, 2=rollover, 3=loop, 4=loop_bidir, 5=irq, 6=invert, 7=irq_pending
    pub on: bool,
    pub ramp: i32,
    pub regs: [u16; 0x20],
}

/// Timer state (2 timers)
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Timer {
    pub scale: u8,
    pub preset: u8,
    pub period: u64,
}

/// ICS2115 synthesizer chip state
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Ics2115 {
    pub voice: Vec<Voice>, // 32 voices
    pub timer: [Timer; 2],
    pub active_osc: u8,
    pub osc_select: u8,
    pub reg_select: u8,
    pub irq_enabled: u8,
    pub irq_pending: u8,
    pub irq_on: bool,
    pub regs: Vec<u16>, // 0x40 global registers
    pub vmode: u8,
    #[cfg_attr(feature = "serde", serde(skip))]
    rom: Arc<Vec<u8>>,
    #[cfg_attr(feature = "serde", serde(skip))]
    tables: Tables,
}

impl Ics2115 {
    /// Create new ICS2115 with sample ROM (port of constructor + device_start)
    pub fn new(rom: Arc<Vec<u8>>) -> Self {
        let tables = Tables::new();

        // Initialize 32 voices to zero
        let mut voice = Vec::with_capacity(32);
        for _ in 0..32 {
            voice.push(Voice {
                osc: Osc {
                    left: 0,
                    acc: 0,
                    start: 0,
                    end: 0,
                    fc: 0,
                    ctl: 0,
                    saddr: 0,
                },
                vol: Vol {
                    left: 0,
                    add: 0,
                    start: 0,
                    end: 0,
                    acc: 0,
                    regacc: 0,
                    incr: 0,
                    pan: 0,
                    mode: 0,
                },
                osc_conf: Flags(0),
                vol_ctrl: Flags(0),
                on: false,
                ramp: 0,
                regs: [0; 0x20],
            });
        }

        let timer = [Timer {
            scale: 0,
            preset: 0,
            period: 0,
        }; 2];

        Ics2115 {
            voice,
            timer,
            active_osc: 0,
            osc_select: 0,
            reg_select: 0,
            irq_enabled: 0,
            irq_pending: 0,
            irq_on: false,
            regs: vec![0; 0x40],
            vmode: 0,
            rom,
            tables,
        }
    }

    /// Reset chip (port of device_reset l.150-189)
    pub fn reset(&mut self) {
        self.irq_enabled = 0;
        self.irq_pending = 0;
        self.active_osc = 31;
        self.osc_select = 0;
        self.reg_select = 0;
        self.vmode = 0;
        self.irq_on = false;

        // Reset timers
        for t in &mut self.timer {
            t.scale = 0;
            t.preset = 0;
            t.period = 0;
        }

        // Reset voices to initial values (not zero)
        for v in &mut self.voice {
            v.osc_conf.set_value(2); // eightbit mode by default
            v.osc.fc = 0;
            v.osc.acc = 0;
            v.osc.start = 0;
            v.osc.end = 0;
            v.osc.ctl = 0;
            v.osc.saddr = 0;
            v.vol.acc = 0;
            v.vol.incr = 0;
            v.vol.start = 0;
            v.vol.end = 0;
            v.vol.pan = 0x7f; // center pan
            v.vol_ctrl.set_value(1); // done bit set
            v.vol.mode = 0;
            v.on = false;
            v.ramp = 0;
        }
    }

    /// Sample rate divisor: 32 * (active_osc + 1)
    pub fn sample_divisor(&self) -> u64 {
        32 * (self.active_osc as u64 + 1)
    }

    /// Read a sample byte from ROM at voice's address space
    pub fn read_sample(&self, v: &Voice, addr: u32) -> u8 {
        // MAME l.486 : adresse sur 24 bits, (saddr << 20) & 0xFFFFFF (saddr est un octet complet)
        let offset = (((v.osc.saddr as u32) << 20) & 0xff_ffff) | (addr & 0xfffff);
        if offset < self.rom.len() as u32 {
            self.rom[offset as usize]
        } else {
            0
        }
    }

    /// Access to tables for testing
    /// Après un chargement d'état : ROM d'échantillons et tables (non sauvegardées).
    pub fn relink(&mut self, rom: Arc<Vec<u8>>) {
        self.rom = rom;
        self.tables = Tables::new();
    }

    pub fn tables(&self) -> &Tables {
        &self.tables
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ulaw_table() {
        let t = Tables::new();
        assert_eq!(t.ulaw[0x00], 32124);
        assert_eq!(t.ulaw[0x0f], 16764);
        assert_eq!(t.ulaw[0x10], 15996);
        assert_eq!(t.ulaw[0x55], 716);
        assert_eq!(t.ulaw[0x7f], 0);
        assert_eq!(t.ulaw[0x80], -32124);
        assert_eq!(t.ulaw[0xff], 0);
    }

    #[test]
    fn test_volume_table() {
        let t = Tables::new();
        assert_eq!(t.volume[0], 0);
        assert_eq!(t.volume[0x100], 1);
        assert_eq!(t.volume[0x7ff], 0x7f);
        assert_eq!(t.volume[0x800], 0x80);
        assert_eq!(t.volume[0xf00], 0x4000);
        assert_eq!(t.volume[0xfff], 0x7fc0);
    }

    #[test]
    fn test_panlaw_table() {
        let t = Tables::new();
        assert_eq!(t.panlaw[0], 0xfff);
        assert_eq!(t.panlaw[1], 16);
        assert_eq!(t.panlaw[2], 15);
        assert_eq!(t.panlaw[0x7f], 10);
        assert_eq!(t.panlaw[0x80], 9);
        assert_eq!(t.panlaw[0xff], 9);
    }

    #[test]
    fn test_reset_state() {
        let rom = Arc::new(vec![0u8; 0x200000]);
        let mut chip = Ics2115::new(rom);
        chip.reset();

        assert_eq!(chip.active_osc, 31);
        assert_eq!(chip.sample_divisor(), 1024);
        assert_eq!(chip.voice[5].osc_conf.value(), 2);
        assert_eq!(chip.voice[5].vol.pan, 0x7f);
        assert_eq!(chip.voice[5].vol_ctrl.value(), 1);
        assert!(!chip.voice[5].on);
    }

    #[test]
    fn test_read_sample() {
        // Build ROM with known pattern: byte at addr a = (a & 0xFF)
        let mut rom_data = vec![0u8; 0x200000];
        for (i, slot) in rom_data.iter_mut().enumerate() {
            *slot = i as u8;
        }
        let rom = Arc::new(rom_data);
        let chip = Ics2115::new(rom);

        // Voice with saddr=1, reading at addr 0x10 -> offset 0x100010
        let mut v = Voice {
            osc: Osc {
                left: 0,
                acc: 0,
                start: 0,
                end: 0,
                fc: 0,
                ctl: 0,
                saddr: 1,
            },
            vol: Vol {
                left: 0,
                add: 0,
                start: 0,
                end: 0,
                acc: 0,
                regacc: 0,
                incr: 0,
                pan: 0,
                mode: 0,
            },
            osc_conf: Flags(0),
            vol_ctrl: Flags(0),
            on: false,
            ramp: 0,
            regs: [0; 0x20],
        };

        let sample = chip.read_sample(&v, 0x10);
        assert_eq!(sample, 0x10); // rom[0x100010] = 0x10

        // saddr = 0x45 : (0x45 << 20) & 0xFFFFFF = 0x500000 (masque 24 bits de MAME, bug vu sur espgal)
        let mut big = vec![0u8; 0x600000];
        big[0x557018] = 0x5A;
        let chip2 = Ics2115::new(Arc::new(big));
        let mut v2 = v.clone();
        v2.osc.saddr = 0x45;
        assert_eq!(chip2.read_sample(&v2, 0x57018), 0x5A);
        // saddr=2 -> offset beyond ROM (0x200000+)
        v.osc.saddr = 2;
        let sample2 = chip.read_sample(&v, 0x10);
        assert_eq!(sample2, 0);
    }
}
