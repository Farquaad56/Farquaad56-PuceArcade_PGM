// license:BSD-3-Clause
// copyright-holders:Alex Marshall, nimitz, austere
// SoundChip impl for the real ICS2115 (ClockedIcs2115)

use crate::sound::SoundChip;
use pgm_ics2115::clocked::ClockedIcs2115;

impl SoundChip for ClockedIcs2115 {
    fn reset(&mut self) {
        ClockedIcs2115::reset(self);
    }

    fn read(&mut self, offset: u8) -> u8 {
        ClockedIcs2115::read(self, offset)
    }

    fn write(&mut self, offset: u8, data: u8) {
        ClockedIcs2115::write(self, offset, data);
    }

    fn irq(&self) -> bool {
        ClockedIcs2115::irq(self)
    }

    fn advance_to(&mut self, ics_time: u64) {
        ClockedIcs2115::advance_to(self, ics_time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::SoundBoard;
    use puce_z80::Cpu;
    use std::sync::Arc;

    fn make_test_rom() -> Arc<Vec<u8>> {
        let mut rom_data = vec![0u8; 0x200000];
        for (i, slot) in rom_data.iter_mut().enumerate() {
            *slot = i as u8;
        }
        Arc::new(rom_data)
    }

    fn make_board() -> SoundBoard<ClockedIcs2115> {
        let chip = ClockedIcs2115::new(make_test_rom());
        SoundBoard::new(chip)
    }

    #[test]
    fn test_z80_program_write_ics_real_chip() {
        let mut board = make_board();
        board.reset();
        board.halted = false;

        // Simple program: store a value to RAM, then HALT
        // LD A,42h ; LD (9000h),A ; HALT
        let prog = [0x3E, 0x42, 0x32, 0x00, 0x90, 0x76];
        board.ram[0..prog.len()].copy_from_slice(&prog);

        let mut cpu = Cpu::new();
        for _ in 0..100 {
            board.tick(&mut cpu);
        }

        // Verify the program executed by checking RAM
        assert_eq!(board.ram[0x9000], 0x42);
    }

    #[test]
    fn test_z80_program_read_ics_real_chip() {
        let mut board = make_board();
        board.reset();
        board.halted = false;

        // Program: select reg 0x4A (IRQ enable), write data, then read back via port 2
        // LD BC,8001h ; LD A,4Ah ; OUT (C),A   -> select register 0x4A
        // LD BC,8002h ; LD A,55h ; OUT (C),A   -> write 0x55 to selected reg
        // LD BC,8001h ; LD A,4Ah ; OUT (C),A   -> re-select register 0x4A
        // LD BC,8002h ; IN A,(C)               -> read back from port 2
        // LD (9000h),A                          -> store result in RAM
        // HALT
        let prog = [
            0x01, 0x01, 0x80, 0x3E, 0x4A, 0xED, 0x79, // select reg 0x4A (port 8001h)
            0x01, 0x02, 0x80, 0x3E, 0x55, 0xED, 0x79, // write data to port 8002h
            0x01, 0x01, 0x80, 0x3E, 0x4A, 0xED, 0x79, // re-select reg 0x4A
            0x01, 0x02, 0x80, 0xED, 0x78, // read from port 8002h
            0x32, 0x00, 0x90, // store to RAM[0x9000]
            0x76, // HALT
        ];
        board.ram[0..prog.len()].copy_from_slice(&prog);

        let mut cpu = Cpu::new();
        for _ in 0..100 {
            board.tick(&mut cpu);
        }

        // Verify the chip received both writes by checking internal state
        assert_eq!(board.chip.chip.irq_enabled, 0x55);
    }

    #[test]
    fn test_z80_program_read_revision() {
        let mut board = make_board();
        board.reset();
        board.halted = false;

        // Program: LD BC,8001h ; LD A,4Ch ; OUT (C),A ; LD BC,8002h ; IN A,(C) ; LD (9000h),A ; HALT
        let prog = [
            0x01, 0x01, 0x80, 0x3E, 0x4C, 0xED, 0x79, 0x01, 0x02, 0x80, 0xED, 0x78, 0x32, 0x00,
            0x90, 0x76,
        ];
        board.ram[0..prog.len()].copy_from_slice(&prog);

        let mut cpu = Cpu::new();
        for _ in 0..100 {
            board.tick(&mut cpu);
        }

        // Read back the revision register (port 2 reads reg[0x4C])
        assert_eq!(board.ram[0x9000], 0x01);
    }

    #[test]
    fn test_board_advance_no_samples() {
        let mut board = make_board();
        board.reset();
        // Z80 is in HALT after reset, so no execution but time advances

        let cpu = &mut Cpu::new();
        board.advance_to(1_000_000, cpu);

        // 320 ICS clocks < 1024 (divisor), so no samples generated
        assert_eq!(board.chip.take_samples().len(), 0);
    }

    #[test]
    fn test_board_advance_generates_samples() {
        let mut board = make_board();
        board.reset();

        let cpu = &mut Cpu::new();
        board.advance_to(32_000_000, cpu);

        // 10240 ICS clocks -> 10 samples (all silence since no voices active)
        let samples = board.chip.take_samples();
        assert_eq!(samples.len(), 10);
        for (_, l, r) in &samples {
            assert_eq!(*l, 0);
            assert_eq!(*r, 0);
        }
    }

    #[test]
    fn test_chip_irq_propagates() {
        let mut board = make_board();
        board.reset();
        board.halted = false;

        // Configure timer to fire quickly and enable IRQ via Z80 interface
        // Write scale=3, preset=0x40 -> period 4160 ICS clocks
        board.chip.write(1, 0x4A); // IRQ enable register
        board.chip.write(2, 1); // enable timer 0 IRQ

        board.chip.write(1, 0x42); // timer 0 scale register
        board.chip.write(2, 3); // scale = 3

        board.chip.write(1, 0x40); // timer 0 preset register
        board.chip.write(2, 0x40); // preset = 64 -> period 4160 ICS clocks

        // Timer period: 4160 ICS clocks -> in ticks: 4160 * 3125 = 13,000,000
        // Advance past that to trigger the IRQ
        let cpu = &mut Cpu::new();
        board.advance_to(18_750_000, cpu);

        assert!(board.chip.irq());
    }
}
