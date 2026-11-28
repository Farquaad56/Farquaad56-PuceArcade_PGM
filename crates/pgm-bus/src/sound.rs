//! PGM Z80 SoundBoard: memory map, ports, latches, pin server.
//! spec: docs/spec/01 §Z80

use pgm_common::clock::{Tick, TICKS_PER_Z80};
use puce_z80::{Cpu, Pins};

/// Single sound chip interface (ICS2115).
pub trait SoundChip {
    fn reset(&mut self);
    fn read(&mut self, offset: u8) -> u8;
    fn write(&mut self, offset: u8, data: u8);
    fn irq(&self) -> bool;
    fn advance_to(&mut self, ics_time: u64);
}

#[cfg(feature = "serde")]
fn default_pins() -> Pins {
    Pins(0)
}

/// Z80 SoundBoard with memory map, ports, latches, and pin server.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SoundBoard<C: SoundChip> {
    pub ram: Vec<u8>,
    pub latch: [u8; 3],
    pub chip: C,
    pub time: Tick,
    pub halted: bool,
    pub nmi_pulse: bool,
    pub reset_ticks: u8,
    /// Pin-server state (last pins, read data, write done).
    /// Sauvegardé à part via `port_state()` (Pins n'est pas sérialisable).
    #[cfg_attr(feature = "serde", serde(skip, default = "default_pins"))]
    last_pins: Pins,
    read_data: Option<u8>,
    write_done: bool,
}

impl<C: SoundChip> SoundBoard<C> {
    /// État interne du serveur de broches (dernières broches, donnée lue, écriture faite), pour les savestates.
    pub fn port_state(&self) -> (u64, Option<u8>, bool) {
        (self.last_pins.0, self.read_data, self.write_done)
    }

    /// Restaure l'état produit par `port_state`.
    pub fn set_port_state(&mut self, st: (u64, Option<u8>, bool)) {
        self.last_pins = Pins(st.0);
        self.read_data = st.1;
        self.write_done = st.2;
    }

    pub fn new(chip: C) -> Self {
        Self {
            ram: vec![0; 0x10000],
            latch: [0; 3],
            chip,
            time: 0,
            halted: true,
            nmi_pulse: false,
            reset_ticks: 0,
            last_pins: Pins(0),
            read_data: None,
            write_done: false,
        }
    }

    /// Reset machine : ram à 0, latches 0, chip.reset(), halted = true (pgm.cpp l.474-478).
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.latch = [0; 3];
        self.chip.reset();
        self.halted = true;
        self.nmi_pulse = false;
        self.reset_ticks = 0;
        self.last_pins = Pins(0);
        self.read_data = None;
        self.write_done = false;
    }

    /// Read a byte from the Z80 memory map (64 Kio RAM).
    pub fn read(&mut self, addr: u16) -> u8 {
        self.ram[addr as usize]
    }

    /// Write a byte to the Z80 memory map.
    pub fn write(&mut self, addr: u16, v: u8) {
        self.ram[addr as usize] = v;
    }

    /// Read from a Z80 I/O port (PGM mapping).
    pub fn input(&mut self, port: u16) -> u8 {
        match port & 0xFF00 {
            0x8200 => self.latch[0],
            0x8400 => self.latch[1],
            0x8100 => self.latch[2],
            0x8000 => {
                // Advance chip before access
                let ics_time = self.time / TICKS_PER_Z80 * (TICKS_PER_Z80 / 3125);
                self.chip.advance_to(ics_time);
                self.chip.read((port & 3) as u8)
            }
            _ => 0,
        }
    }

    /// Write to a Z80 I/O port (PGM mapping).
    pub fn output(&mut self, port: u16, v: u8) {
        match port & 0xFF00 {
            0x8000 => {
                // Advance chip before access
                let ics_time = self.time / TICKS_PER_Z80 * (TICKS_PER_Z80 / 3125);
                self.chip.advance_to(ics_time);
                self.chip.write((port & 3) as u8, v);
            }
            0x8200 => {
                let ics_time = self.time / TICKS_PER_Z80 * (TICKS_PER_Z80 / 3125);
                self.chip.advance_to(ics_time);
                self.latch[0] = v;
            }
            0x8400 => {
                let ics_time = self.time / TICKS_PER_Z80 * (TICKS_PER_Z80 / 3125);
                self.chip.advance_to(ics_time);
                self.latch[1] = v;
            }
            0x8100 => {
                let ics_time = self.time / TICKS_PER_Z80 * (TICKS_PER_Z80 / 3125);
                self.chip.advance_to(ics_time);
                self.latch[2] = v;
            }
            _ => {} // unmapped: ignored
        }
    }

    /// Read latch from 68000 side.
    pub fn m68k_latch_read(&self, n: usize) -> u8 {
        if n < 3 {
            self.latch[n]
        } else {
            0
        }
    }

    /// Write latch from 68000 side (n=0 triggers NMI pulse).
    pub fn m68k_latch_write(&mut self, n: usize, v: u8) {
        if n < 3 {
            self.latch[n] = v;
        }
        if n == 0 {
            self.nmi_pulse = true;
        }
    }

    /// Control Z80 (port 0xC00008).
    pub fn control(&mut self, data: u16) {
        if data == 0x5050 {
            // Reset ICS2115 + release Z80 from HALT + reset Z80
            self.chip.reset();
            self.halted = false;
            self.reset_ticks = 3;
        } else {
            self.halted = true;
        }
    }

    /// Serve one T-state of the Z80 CPU via pin-level interaction.
    pub fn tick(&mut self, cpu: &mut Cpu) {
        // If halted by 68000, time advances but CPU doesn't execute
        if self.halted {
            self.time += TICKS_PER_Z80;
            return;
        }

        // Build input pins for this tick based on previous outputs
        let mut pins_in = Pins(0);

        // Handle read requests from previous tick's outputs
        let last = self.last_pins;
        let mem_rd = last.has(Pins::MREQ) && last.has(Pins::RD);
        let io_rd = last.has(Pins::IORQ) && last.has(Pins::RD) && !last.has(Pins::M1);
        let ack = last.is_int_ack();

        if mem_rd || io_rd || ack {
            // Provide data requested by previous outputs
            let data = match self.read_data.take() {
                Some(d) => d,
                None => {
                    let d = if mem_rd {
                        self.read(last.addr())
                    } else if io_rd {
                        self.input(last.addr())
                    } else {
                        0xFF // INT ACK returns opcode (not used in PGM)
                    };
                    self.read_data = Some(d);
                    d
                }
            };
            pins_in = pins_in.set_data(data);
        } else {
            self.read_data = None;
        }

        // Handle write requests from previous tick's outputs
        let mem_wr = last.has(Pins::MREQ) && last.has(Pins::WR);
        let io_wr = last.has(Pins::IORQ) && last.has(Pins::WR);
        if mem_wr || io_wr {
            if !self.write_done {
                if mem_wr {
                    self.write(last.addr(), last.data());
                } else {
                    self.output(last.addr(), last.data());
                }
                self.write_done = true;
            }
        } else {
            self.write_done = false;
        }

        // Advance chip to current time before sampling INT
        let ics_time = self.time / TICKS_PER_Z80 * (TICKS_PER_Z80 / 3125);
        self.chip.advance_to(ics_time);

        // Forward interrupt lines
        if self.chip.irq() {
            pins_in = pins_in.with(Pins::INT);
        }

        // NMI pulse: one T-state, then clear
        if self.nmi_pulse {
            pins_in = pins_in.with(Pins::NMI);
            self.nmi_pulse = false;
        }

        // RESET while reset_ticks > 0
        if self.reset_ticks > 0 {
            pins_in = pins_in.with(Pins::RESET);
            self.reset_ticks -= 1;
        }

        // Execute one T-state
        let out = cpu.tick(pins_in);
        self.last_pins = out;
        self.time += TICKS_PER_Z80;
    }

    /// Advance the sound board to a given time (catch-up loop).
    pub fn advance_to(&mut self, now: Tick, cpu: &mut Cpu) {
        while self.time + TICKS_PER_Z80 <= now {
            self.tick(cpu);
        }
        // Final chip advance
        let ics_time = self.time / TICKS_PER_Z80 * (TICKS_PER_Z80 / 3125);
        self.chip.advance_to(ics_time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chip_stub::NullChip;

    fn make_board() -> SoundBoard<NullChip> {
        let chip = NullChip::new();
        SoundBoard::new(chip)
    }

    #[test]
    fn test_ram_rw() {
        let mut board = make_board();
        board.write(0x1234, 0xAB);
        assert_eq!(board.read(0x1234), 0xAB);
    }

    #[test]
    fn test_latches_m68k_side() {
        let mut board = make_board();
        board.m68k_latch_write(1, 0x5A);
        assert_eq!(board.m68k_latch_read(1), 0x5A);
    }

    #[test]
    fn test_nmi_pulse_on_latch0() {
        let mut board = make_board();
        board.m68k_latch_write(0, 0xFF);
        assert!(board.nmi_pulse);
    }

    #[test]
    fn test_control_halt_release() {
        let mut board = make_board();
        board.reset();
        assert!(board.halted);

        board.control(0x5050);
        assert!(!board.halted);
        assert_eq!(board.reset_ticks, 3);

        board.control(0x0000);
        assert!(board.halted);
    }

    #[test]
    fn test_halt_advances_time() {
        let mut board = make_board();
        board.reset();
        // halted = true after reset

        let cpu = &mut Cpu::new();
        for _ in 0..10 {
            board.tick(cpu);
        }

        assert_eq!(board.time, 10 * TICKS_PER_Z80);
    }

    #[test]
    fn test_z80_program_read_latch() {
        let mut board = make_board();
        board.reset();
        board.halted = false; // release for testing

        // Program: LD BC,8400h ; IN A,(C) ; LD (9000h),A ; HALT
        let prog = [0x01, 0x00, 0x84, 0xED, 0x78, 0x32, 0x00, 0x90, 0x76];
        board.ram[0..prog.len()].copy_from_slice(&prog);

        board.m68k_latch_write(1, 0x5A);

        let mut cpu = Cpu::new();
        for _ in 0..100 {
            board.tick(&mut cpu);
        }

        assert_eq!(board.ram[0x9000], 0x5A);
    }

    #[test]
    fn test_z80_program_write_ics() {
        let mut board = make_board();
        board.reset();
        board.halted = false;

        // Program: LD BC,8001h ; LD A,4Fh ; OUT (C),A ; HALT
        let prog = [0x01, 0x01, 0x80, 0x3E, 0x4F, 0xED, 0x79, 0x76];
        board.ram[0..prog.len()].copy_from_slice(&prog);

        let mut cpu = Cpu::new();
        for _ in 0..100 {
            board.tick(&mut cpu);
        }

        assert_eq!(board.chip.log, vec![(1, 0x4F)]);
    }

    #[test]
    fn test_z80_program_write_latch2() {
        let mut board = make_board();
        board.reset();
        board.halted = false;

        // Program: LD BC,8100h ; LD A,77h ; OUT (C),A ; HALT
        let prog = [0x01, 0x00, 0x81, 0x3E, 0x77, 0xED, 0x79, 0x76];
        board.ram[0..prog.len()].copy_from_slice(&prog);

        let mut cpu = Cpu::new();
        for _ in 0..100 {
            board.tick(&mut cpu);
        }

        assert_eq!(board.m68k_latch_read(2), 0x77);
    }

    #[test]
    fn test_z80_nmi() {
        let mut board = make_board();
        board.reset();
        board.halted = false;

        // Program: IM 1 ; EI ; HALT
        let prog = [0xED, 0x56, 0xFB, 0x76];
        board.ram[0..prog.len()].copy_from_slice(&prog);

        // NMI handler at 0x66: LD A,66h ; LD (9001h),A ; HALT
        let nmi = [0x3E, 0x66, 0x32, 0x01, 0x90, 0x76];
        board.ram[0x66..0x66 + nmi.len()].copy_from_slice(&nmi);

        let mut cpu = Cpu::new();
        for _ in 0..50 {
            board.tick(&mut cpu);
        }

        // Trigger NMI via latch 0 write
        board.m68k_latch_write(0, 1);

        for _ in 0..100 {
            board.tick(&mut cpu);
        }

        assert_eq!(board.ram[0x9001], 0x66);
    }

    #[test]
    fn test_z80_int_im1() {
        let mut board = make_board();
        board.reset();
        board.halted = false;

        // Program: IM 1 ; EI ; HALT
        let prog = [0xED, 0x56, 0xFB, 0x76];
        board.ram[0..prog.len()].copy_from_slice(&prog);

        // ISR at 0x38: LD A,38h ; LD (9002h),A ; HALT
        let isr = [0x3E, 0x38, 0x32, 0x02, 0x90, 0x76];
        board.ram[0x38..0x38 + isr.len()].copy_from_slice(&isr);

        board.chip.irq = true;

        let mut cpu = Cpu::new();
        for _ in 0..200 {
            board.tick(&mut cpu);
        }

        assert_eq!(board.ram[0x9002], 0x38);
    }

    #[test]
    fn test_unmapped_io() {
        let mut board = make_board();
        assert_eq!(board.input(0x8300), 0);
        // output to unmapped port should not crash or affect state
        board.output(0x9000, 1);
    }

    #[test]
    fn test_reset_ticks() {
        let mut board = make_board();
        board.reset();
        board.halted = false;

        // Simple program that increments A and stores to RAM
        let prog = [0x3C, 0x32, 0x00, 0x90, 0xC3, 0xFF, 0xFF]; // INC A, LD (9000h),A, JMP -1
        board.ram[0..prog.len()].copy_from_slice(&prog);

        board.control(0x5050); // release with reset_ticks = 3

        let mut cpu = Cpu::new();
        for _ in 0..200 {
            board.tick(&mut cpu);
        }

        // After 3 ticks of RESET, PC should be back at 0 and program running
        assert!(board.ram[0x9000] > 0);
    }
}
