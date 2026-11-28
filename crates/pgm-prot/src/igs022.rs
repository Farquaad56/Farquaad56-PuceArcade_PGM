// license:BSD-3-Clause
// copyright-holders:David Haywood, ElSemi
// Ported from ref/mame-pgm/igs022.cpp (lines 29-416) and igs022.h.
// La RAM partagée (sharedprotram, 0x2000 mots) et la ROM igs022 (u16 petit-boutistes) sont passées en paramètre.

pub const NUM_REGS: usize = 0x300;
pub const STACK_SIZE: usize = 0x100;

/// Mot n de la ROM igs022 (ROM_REGION16_LE). PORT-NOTE: hors ROM -> 0 (UB en C++).
fn protrom(rom: &[u8], i: usize) -> u16 {
    match (rom.get(2 * i), rom.get(2 * i + 1)) {
        (Some(&lo), Some(&hi)) => lo as u16 | ((hi as u16) << 8),
        _ => 0,
    }
}

/// PORT-NOTE: écriture hors de la RAM partagée ignorée (UB en C++).
fn shared_w(shared: &mut [u16], i: usize, v: u16) {
    if let Some(w) = shared.get_mut(i) {
        *w = v;
    }
}

fn shared_r(shared: &[u16], i: usize) -> u16 {
    shared.get(i).copied().unwrap_or(0)
}

/// IGS022 : DMA chiffré + petite machine à registres/pile.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Igs022 {
    pub regs: Vec<u32>,
    pub stack: Vec<u32>,
    pub stack_ptr: u8,
}

impl Default for Igs022 {
    fn default() -> Self {
        Self::new()
    }
}

impl Igs022 {
    /// device_start.
    pub fn new() -> Self {
        Igs022 {
            regs: vec![0; NUM_REGS],
            stack: vec![0; STACK_SIZE],
            stack_ptr: 0,
        }
    }

    /// device_reset : RAM remplie de 0xA55A, DMA automatique (paramètres en ROM 0x100-0x106), version en 0x2A2.
    pub fn reset(&mut self, shared: &mut [u16], rom: &[u8]) {
        self.regs.iter_mut().for_each(|r| *r = 0);
        self.stack.iter_mut().for_each(|s| *s = 0);
        self.stack_ptr = 0;

        for i in 0..0x4000 / 2 {
            shared_w(shared, i, 0xa55a);
        }

        let mut src = protrom(rom, 0x100 / 2);
        let dst = protrom(rom, 0x102 / 2) as u32;
        let size = protrom(rom, 0x104 / 2);
        let mut mode = protrom(rom, 0x106 / 2);

        mode = mode.swap_bytes();

        src >>= 1;

        self.do_dma(shared, rom, src, dst as u16, size, mode);

        shared_w(shared, 0x2a2 / 2, protrom(rom, 0x114 / 2));
    }

    /// do_dma : ROM igs022 -> RAM partagée.
    pub fn do_dma(
        &mut self,
        shared: &mut [u16],
        rom: &[u8],
        src: u16,
        dst: u16,
        size: u16,
        mut mode: u16,
    ) {
        let param = mode >> 8;

        mode &= 0x7;

        match mode {
            0..=4 => {
                for x in 0..size as usize {
                    let mut dat = protrom(rom, src as usize + x);

                    let extraoffset = (param & 0xff) as u8;
                    let taboff = (((x * 2) as u32 + extraoffset as u32) & 0xff) as usize;

                    let tb = |i: usize| rom.get(i).copied().unwrap_or(0) as u16;
                    let mut extraxor = (tb(taboff + 1) << 8) | tb(taboff);

                    match mode {
                        1 => dat = dat.wrapping_sub(extraxor),
                        2 => dat = dat.wrapping_add(extraxor),
                        3 => dat ^= extraxor,
                        4 => {
                            extraxor = 0;

                            if (x & 0x003) == 0x000 {
                                extraxor |= 0x0049; // 'I'
                            }
                            if (x & 0x003) == 0x001 {
                                extraxor |= 0x0047; // 'G'
                            }
                            if (x & 0x003) == 0x002 {
                                extraxor |= 0x0053; // 'S'
                            }
                            if (x & 0x003) == 0x003 {
                                extraxor |= 0x0020; // ' '
                            }

                            if (x & 0x300) == 0x000 {
                                extraxor |= 0x4900; // 'I'
                            }
                            if (x & 0x300) == 0x100 {
                                extraxor |= 0x4700; // 'G'
                            }
                            if (x & 0x300) == 0x200 {
                                extraxor |= 0x5300; // 'S'
                            }
                            if (x & 0x300) == 0x300 {
                                extraxor |= 0x2000; // ' '
                            }

                            dat = dat.wrapping_sub(extraxor);
                        }
                        _ => {} // 0 : copie simple
                    }

                    shared_w(shared, dst as usize + x, dat);
                }
            }
            5 => {
                // copie octets échangés
                for x in 0..size as usize {
                    let dat = protrom(rom, src as usize + x).swap_bytes();
                    shared_w(shared, dst as usize + x, dat);
                }
            }
            6 => {
                // copie quartets échangés
                for x in 0..size as usize {
                    let dat = protrom(rom, src as usize + x);
                    let dat = ((dat & 0xf0f0) >> 4) | ((dat & 0x0f0f) << 4);
                    shared_w(shared, dst as usize + x, dat);
                }
            }
            _ => {} // 7 : non géré (MAME : logerror)
        }
    }

    pub fn push_stack(&mut self, data: u32) {
        if (self.stack_ptr as usize) < STACK_SIZE - 1 {
            self.stack_ptr += 1;
        }

        self.stack[self.stack_ptr as usize] = data;
    }

    pub fn pop_stack(&mut self) -> u32 {
        let data = self.stack[self.stack_ptr as usize];

        if self.stack_ptr > 0 {
            self.stack_ptr -= 1;
        }

        data
    }

    pub fn read_reg(&mut self, offset: u16) -> u32 {
        if (offset as usize) < NUM_REGS {
            self.regs[offset as usize]
        } else if offset == 0x400 {
            self.pop_stack()
        } else {
            0 // Invalid!
        }
    }

    pub fn write_reg(&mut self, offset: u16, data: u32) {
        if (offset as usize) < NUM_REGS {
            self.regs[offset as usize] = data;
        } else if offset == 0x300 {
            self.push_stack(data);
        }
        // sinon : invalide
    }

    fn handle_incomplete_command(&mut self, shared: &mut [u16], _cmd: u16, res: u16) {
        shared_w(shared, 0x202 / 2, res);
    }

    /// handle_command : commande en 0x200 de la RAM partagée.
    pub fn handle_command(&mut self, shared: &mut [u16], rom: &[u8]) {
        let cmd = shared_r(shared, 0x200 / 2);

        match cmd {
            0x12 => {
                // Push
                let data = ((shared_r(shared, 0x288 / 2) as u32) << 16).wrapping_add(shared_r(
                    shared,
                    0x28a / 2,
                )
                    as u32);

                self.push_stack(data);

                shared_w(shared, 0x202 / 2, 0x23);
            }

            0x2d => self.handle_incomplete_command(shared, cmd, 0x3c), // killbld

            0x45 => {
                // Pop
                let data = self.pop_stack();

                shared_w(shared, 0x28c / 2, ((data >> 16) & 0xffff) as u16);
                shared_w(shared, 0x28e / 2, (data & 0xffff) as u16);

                shared_w(shared, 0x202 / 2, 0x56);
            }

            0x4f => {
                // DMA depuis la ROM de protection
                let src = shared_r(shared, 0x290 / 2) >> 1;
                let dst = shared_r(shared, 0x292 / 2);
                let size = shared_r(shared, 0x294 / 2);
                let mode = shared_r(shared, 0x296 / 2);

                self.do_dma(shared, rom, src, dst, size, mode);

                shared_w(shared, 0x202 / 2, 0x5e);
            }

            0x5a => self.handle_incomplete_command(shared, cmd, 0x4b), // killbld

            0x6d => self.handle_command_6d(shared),

            _ => {} // MAME : logerror UNKNOWN
        }
    }

    /// handle_command_6d : opérations sur la RAM de l'ASIC.
    fn handle_command_6d(&mut self, shared: &mut [u16]) {
        let p1 = ((shared_r(shared, 0x298 / 2) as u32) << 16) | shared_r(shared, 0x29a / 2) as u32;
        let p2 = ((shared_r(shared, 0x29c / 2) as u32) << 16) | shared_r(shared, 0x29e / 2) as u32;

        match p2 & 0xffff {
            0x0 => {
                // Add
                let src1 = (p1 >> 16) as u16;
                let src2 = p1 as u16;
                let dst = (p2 >> 16) as u16;
                let data1 = self.read_reg(src1);
                let data2 = self.read_reg(src2);
                let res = data1.wrapping_add(data2);
                self.write_reg(dst, res);
            }
            0x1 => {
                // Sub (src1 - src2)
                let src1 = (p1 >> 16) as u16;
                let src2 = p1 as u16;
                let dst = (p2 >> 16) as u16;
                let data1 = self.read_reg(src1);
                let data2 = self.read_reg(src2);
                let res = data1.wrapping_sub(data2);
                self.write_reg(dst, res);
            }
            0x6 => {
                // Sub (src2 - src1)
                let src1 = (p1 >> 16) as u16;
                let src2 = p1 as u16;
                let dst = (p2 >> 16) as u16;
                let data1 = self.read_reg(src1);
                let data2 = self.read_reg(src2);
                let res = data2.wrapping_sub(data1);
                self.write_reg(dst, res);
            }
            0x9 => {
                // Set (RAM partagée -> ASIC)
                let dst = (p2 >> 16) as u16;
                self.write_reg(dst, p1);
            }
            0xa => {
                // Get (ASIC -> RAM partagée). PORT-NOTE: m_regs[src] hors limites -> 0 (UB en C++).
                let src = (p1 >> 16) as usize;
                let data = self.regs.get(src).copied().unwrap_or(0);
                shared_w(shared, 0x29c / 2, ((data >> 16) & 0xffff) as u16);
                shared_w(shared, 0x29e / 2, (data & 0xffff) as u16);
            }
            _ => {}
        }

        shared_w(shared, 0x202 / 2, 0x7c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rom_with(words: &[(usize, u16)]) -> Vec<u8> {
        let mut r = vec![0u8; 0x1000];
        for &(i, w) in words {
            r[2 * i] = w as u8;
            r[2 * i + 1] = (w >> 8) as u8;
        }
        r
    }

    #[test]
    fn stack_push_pop() {
        let mut c = Igs022::new();
        assert_eq!(c.pop_stack(), 0);
        c.push_stack(1);
        c.push_stack(2);
        assert_eq!(c.stack_ptr, 2);
        assert_eq!(c.pop_stack(), 2);
        assert_eq!(c.pop_stack(), 1);
        assert_eq!(c.pop_stack(), 0); // ptr reste à 0
        for i in 0..300 {
            c.push_stack(i);
        }
        assert_eq!(c.stack_ptr, 0xff);
        c.write_reg(0x300, 7); // push via registre
        assert_eq!(c.read_reg(0x400), 7);
        c.write_reg(5, 0x1234_5678);
        assert_eq!(c.read_reg(5), 0x1234_5678);
        assert_eq!(c.read_reg(0x500), 0);
    }

    #[test]
    fn reset_auto_dma() {
        // src 0x200 (octets -> mot 0x100), dst 0x10, size 2, mode 0x0500 (swapendian -> 0x0005 : octets échangés)
        let rom = rom_with(&[
            (0x80, 0x0200),
            (0x81, 0x0010),
            (0x82, 2),
            (0x83, 0x0500),
            (0x8a, 0xBEEF),
            (0x100, 0x1234),
            (0x101, 0xABCD),
        ]);
        let mut shared = vec![0u16; 0x2000];
        let mut c = Igs022::new();
        c.reset(&mut shared, &rom);
        assert_eq!(shared[0], 0xa55a);
        assert_eq!(shared[0x10], 0x3412);
        assert_eq!(shared[0x11], 0xCDAB);
        assert_eq!(shared[0x12], 0xa55a);
        assert_eq!(shared[0x2a2 / 2], 0xBEEF);
    }

    #[test]
    fn dma_modes() {
        let mut rom = rom_with(&[(0x100, 0x1000), (0x101, 0x2000)]);
        rom[0] = 0x01;
        rom[1] = 0x02; // table : mot 0x0201
        rom[2] = 0x03;
        rom[3] = 0x04; // 0x0403
        let mut c = Igs022::new();
        let mut sh = vec![0u16; 0x2000];
        c.do_dma(&mut sh, &rom, 0x100, 0, 2, 1);
        assert_eq!(
            &sh[0..2],
            &[0x1000u16.wrapping_sub(0x0201), 0x2000 - 0x0403]
        );
        c.do_dma(&mut sh, &rom, 0x100, 0, 2, 2);
        assert_eq!(&sh[0..2], &[0x1201, 0x2403]);
        c.do_dma(&mut sh, &rom, 0x100, 0, 2, 3);
        assert_eq!(&sh[0..2], &[0x1201, 0x2403]);
        // param 1 (décalage impair) : taboff 1 -> (rom[2] << 8) | rom[1] = 0x0302
        c.do_dma(&mut sh, &rom, 0x100, 0, 1, 0x0103);
        assert_eq!(sh[0], 0x1000 ^ 0x0302);
        c.do_dma(&mut sh, &rom, 0x100, 0, 2, 4); // 'I'|'I'<<8, 'G'|'I'<<8
        assert_eq!(
            &sh[0..2],
            &[
                0x1000u16.wrapping_sub(0x4949),
                0x2000u16.wrapping_sub(0x4947)
            ]
        );
        c.do_dma(&mut sh, &rom, 0x100, 0, 2, 6);
        assert_eq!(&sh[0..2], &[0x0100, 0x0200]);
        c.do_dma(&mut sh, &rom, 0x100, 0x1fff, 2, 0); // dépassement ignoré
        assert_eq!(sh[0x1fff], 0x1000);
    }

    #[test]
    fn commands() {
        let rom = vec![0u8; 0x100];
        let mut c = Igs022::new();
        let mut sh = vec![0u16; 0x2000];
        sh[0x100] = 0x12;
        sh[0x288 / 2] = 0x1111;
        sh[0x28a / 2] = 0x2222;
        c.handle_command(&mut sh, &rom);
        assert_eq!(sh[0x101], 0x23);
        sh[0x100] = 0x45;
        c.handle_command(&mut sh, &rom);
        assert_eq!(
            (sh[0x28c / 2], sh[0x28e / 2], sh[0x101]),
            (0x1111, 0x2222, 0x56)
        );
        sh[0x100] = 0x2d;
        c.handle_command(&mut sh, &rom);
        assert_eq!(sh[0x101], 0x3c);
        sh[0x100] = 0x5a;
        c.handle_command(&mut sh, &rom);
        assert_eq!(sh[0x101], 0x4b);
        // 0x6d : SET [3] = 0x00050007 ; SET [4] = 2 ; SUB2 [6] = [4] - [3] ; GET [6]
        sh[0x100] = 0x6d;
        let six = |sh: &mut Vec<u16>, p1: u32, p2: u32| {
            sh[0x298 / 2] = (p1 >> 16) as u16;
            sh[0x29a / 2] = p1 as u16;
            sh[0x29c / 2] = (p2 >> 16) as u16;
            sh[0x29e / 2] = p2 as u16;
        };
        six(&mut sh, 0x0005_0007, 0x0003_0009);
        c.handle_command(&mut sh, &rom);
        six(&mut sh, 2, 0x0004_0009);
        c.handle_command(&mut sh, &rom);
        six(&mut sh, 0x0003_0004, 0x0006_0006);
        c.handle_command(&mut sh, &rom);
        assert_eq!(c.regs[6], 2u32.wrapping_sub(0x0005_0007));
        six(&mut sh, 0x0006_0000, 0x0000_000a);
        c.handle_command(&mut sh, &rom);
        assert_eq!(
            (sh[0x29c / 2], sh[0x29e / 2], sh[0x101]),
            (0xfffa, 0xfffb, 0x7c)
        );
    }
}
