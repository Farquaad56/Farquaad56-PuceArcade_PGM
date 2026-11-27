// Oracle ICS2115 : comparaison aux vecteurs de MAME (tests-data/ics2115)
// Reproduction en Rust du pilote tools/ics2115_golden.cpp sur ClockedIcs2115.

use pgm_ics2115::clocked::ClockedIcs2115;
use std::fs;
use std::path::PathBuf;

fn test_rom() -> Vec<u8> {
    let mut rom = vec![0u8; 0x200000];
    for (i, slot) in rom.iter_mut().enumerate() {
        let h: u32 = (i as u32).wrapping_mul(0x9E3779B1);
        *slot = ((h ^ (h >> 15)) & 0xFF) as u8;
    }
    rom
}

fn data_dir() -> PathBuf {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    PathBuf::from(manifest).join("../../tests-data/ics2115")
}

#[allow(clippy::upper_case_acronyms)]
enum OpKind {
    W16,
    WHI,
    WLO,
    RDREG,
}

struct Op {
    before: i32,
    kind: OpKind,
    reg: u8,
    val: u16,
}

#[allow(clippy::too_many_arguments)]
fn voice(
    ops: &mut Vec<Op>,
    before: i32,
    osc: i32,
    start: u32,
    end: u32,
    addr: u32,
    fc: u16,
    conf: u8,
    volacc: u16,
    pan: u8,
    vctl: u8,
) {
    voice_full(
        ops, before, osc, start, end, addr, fc, conf, volacc, pan, vctl, 0, 0, 0, 0,
    );
}

#[allow(clippy::too_many_arguments)]
fn voice_full(
    ops: &mut Vec<Op>,
    before: i32,
    osc: i32,
    start: u32,
    end: u32,
    addr: u32,
    fc: u16,
    conf: u8,
    volacc: u16,
    pan: u8,
    vctl: u8,
    vstart: u8,
    vend: u8,
    vinc: u8,
    saddr: u8,
) {
    ops.push(Op {
        before,
        kind: OpKind::W16,
        reg: 0x4f,
        val: osc as u16,
    });
    ops.push(Op {
        before,
        kind: OpKind::W16,
        reg: 0x01,
        val: fc,
    });
    let start_shifted = (start << 12) >> 16;
    ops.push(Op {
        before,
        kind: OpKind::W16,
        reg: 0x02,
        val: start_shifted as u16,
    });
    let start_hi = (((start << 12) >> 8) & 0xFF) << 8;
    ops.push(Op {
        before,
        kind: OpKind::WHI,
        reg: 0x03,
        val: start_hi as u16,
    });
    let end_shifted = (end << 12) >> 16;
    ops.push(Op {
        before,
        kind: OpKind::W16,
        reg: 0x04,
        val: end_shifted as u16,
    });
    let end_hi = (((end << 12) >> 8) & 0xFF) << 8;
    ops.push(Op {
        before,
        kind: OpKind::WHI,
        reg: 0x05,
        val: end_hi as u16,
    });
    let addr_shifted = (addr << 12) >> 16;
    ops.push(Op {
        before,
        kind: OpKind::W16,
        reg: 0x0a,
        val: addr_shifted as u16,
    });
    let addr_lo = ((addr << 12) & 0xFFF8) as u16;
    ops.push(Op {
        before,
        kind: OpKind::W16,
        reg: 0x0b,
        val: addr_lo,
    });
    ops.push(Op {
        before,
        kind: OpKind::WHI,
        reg: 0x06,
        val: (vinc as u16) << 8,
    });
    ops.push(Op {
        before,
        kind: OpKind::WLO,
        reg: 0x07,
        val: vstart as u16,
    });
    ops.push(Op {
        before,
        kind: OpKind::WLO,
        reg: 0x08,
        val: vend as u16,
    });
    ops.push(Op {
        before,
        kind: OpKind::W16,
        reg: 0x09,
        val: volacc,
    });
    ops.push(Op {
        before,
        kind: OpKind::WHI,
        reg: 0x0c,
        val: (pan as u16) << 8,
    });
    ops.push(Op {
        before,
        kind: OpKind::WHI,
        reg: 0x0d,
        val: (vctl as u16) << 8,
    });
    ops.push(Op {
        before,
        kind: OpKind::WHI,
        reg: 0x11,
        val: (saddr as u16) << 8,
    });
    ops.push(Op {
        before,
        kind: OpKind::WHI,
        reg: 0x00,
        val: (conf as u16) << 8,
    });
    ops.push(Op {
        before,
        kind: OpKind::WHI,
        reg: 0x10,
        val: 0x0000,
    }); // key on
}

fn apply_op(chip: &mut ClockedIcs2115, op: &Op) {
    chip.write(1, op.reg);
    match op.kind {
        OpKind::W16 => {
            chip.write(2, (op.val & 0xFF) as u8);
            chip.write(3, ((op.val >> 8) & 0xFF) as u8);
        }
        OpKind::WHI => {
            chip.write(3, ((op.val >> 8) & 0xFF) as u8);
        }
        OpKind::WLO => {
            chip.write(2, (op.val & 0xFF) as u8);
        }
        OpKind::RDREG => {
            let _ = chip.read(2);
            let _ = chip.read(3);
        }
    }
}

fn run_scenario(name: &str, n: i32, ops: Vec<Op>) -> bool {
    let rom = test_rom();
    let mut chip = ClockedIcs2115::new(std::sync::Arc::new(rom));

    let dir = data_dir();
    let out_path = dir.join(format!("{}_o.bin", name));
    let stat_path = dir.join(format!("{}_s.bin", name));
    let irq_path = dir.join(format!("{}_i.bin", name));

    let expected_out =
        fs::read(&out_path).unwrap_or_else(|e| panic!("Cannot read {}: {}", out_path.display(), e));
    let expected_stat = fs::read(&stat_path)
        .unwrap_or_else(|e| panic!("Cannot read {}: {}", stat_path.display(), e));
    let expected_irq =
        fs::read(&irq_path).unwrap_or_else(|e| panic!("Cannot read {}: {}", irq_path.display(), e));

    // Parse expected output (pairs of i32 LE)
    let mut exp_samples: Vec<(i32, i32)> = Vec::new();
    for chunk in expected_out.chunks(8) {
        if chunk.len() < 8 {
            break;
        }
        let l = i32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let r = i32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
        exp_samples.push((l, r));
    }

    assert_eq!(
        exp_samples.len(),
        n as usize,
        "{}: expected {} samples",
        name,
        n
    );
    assert_eq!(
        expected_stat.len(),
        n as usize,
        "{}: status length mismatch",
        name
    );
    assert_eq!(
        expected_irq.len(),
        n as usize,
        "{}: irq length mismatch",
        name
    );

    let mut op_idx = 0;
    let mut pass = true;

    for k in 1..=n {
        // Apply operations scheduled "before k" (at time (k-1)*d)
        while op_idx < ops.len() && ops[op_idx].before <= k {
            apply_op(&mut chip, &ops[op_idx]);
            op_idx += 1;
        }

        // Advance to generate sample k
        let divisor = chip.divisor;
        let target_time = (k as u64) * divisor;
        chip.advance_to(target_time);

        // Get the generated sample
        let samples = chip.take_samples();
        assert_eq!(samples.len(), 1, "{}: expected 1 sample at k={}", name, k);
        let (_, got_l, got_r) = samples[0];

        // Compare with expected
        let (exp_l, exp_r) = exp_samples[k as usize - 1];
        if got_l != exp_l || got_r != exp_r {
            eprintln!(
                "{}: sample {} mismatch: expected ({}, {}) got ({}, {})",
                name, k, exp_l, exp_r, got_l, got_r
            );
            pass = false;
            break;
        }

        // Compare status register
        let got_stat = chip.read(0);
        if got_stat != expected_stat[k as usize - 1] {
            eprintln!(
                "{}: sample {} status mismatch: expected {:02x} got {:02x}",
                name,
                k,
                expected_stat[k as usize - 1],
                got_stat
            );
            pass = false;
            break;
        }

        // Compare IRQ line
        let got_irq = if chip.irq() { 1u8 } else { 0u8 };
        if got_irq != expected_irq[k as usize - 1] {
            eprintln!(
                "{}: sample {} irq mismatch: expected {} got {}",
                name,
                k,
                expected_irq[k as usize - 1],
                got_irq
            );
            pass = false;
            break;
        }
    }

    if pass {
        println!("PASS: {}", name);
    } else {
        println!("FAIL: {}", name);
    }

    pass
}

#[test]
fn oracle_all_scenarios() {
    let scenarios = vec![
        ("silence", 1000, vec![]),
        ("pcm8", 1500, {
            let mut ops = vec![];
            voice(
                &mut ops, 1, 0, 0x1000, 0x1800, 0x1000, 0x0800, 0x04, 0xF000, 0x7f, 0x01,
            );
            ops
        }),
        ("pcm16_loop", 3000, {
            let mut ops = vec![];
            voice(
                &mut ops, 1, 0, 0x2000, 0x2400, 0x2000, 0x0300, 0x08, 0xE000, 0x20, 0x01,
            );
            ops
        }),
        ("ulaw_bidir", 3000, {
            let mut ops = vec![];
            voice(
                &mut ops,
                1,
                0,
                0x3000,
                0x3200,
                0x3000,
                0x0500,
                0x01 | 0x08 | 0x10,
                0xD000,
                0xe0,
                0x01,
            );
            ops
        }),
        ("vol_env", 3000, {
            let mut ops = vec![];
            voice_full(
                &mut ops,
                1,
                0,
                0x4000,
                0x4400,
                0x4000,
                0x0400,
                0x04 | 0x08,
                0x2000,
                0x7f,
                0x08,
                0x10,
                0xF0,
                0x45,
                0,
            );
            ops
        }),
        ("irq_osc", 400, {
            let mut ops = vec![];
            voice(
                &mut ops,
                1,
                0,
                0x5000,
                0x5100,
                0x5000,
                0x0800,
                0x04 | 0x20,
                0xF000,
                0x7f,
                0x01,
            );
            ops.push(Op {
                before: 200,
                kind: OpKind::RDREG,
                reg: 0x0f,
                val: 0,
            });
            ops
        }),
        ("timers", 1000, {
            let ops = vec![
                Op {
                    before: 1,
                    kind: OpKind::WLO,
                    reg: 0x4a,
                    val: 0x01,
                },
                Op {
                    before: 1,
                    kind: OpKind::WLO,
                    reg: 0x42,
                    val: 0x03,
                },
                Op {
                    before: 1,
                    kind: OpKind::WLO,
                    reg: 0x40,
                    val: 0x40,
                },
                Op {
                    before: 100,
                    kind: OpKind::RDREG,
                    reg: 0x40,
                    val: 0,
                },
                Op {
                    before: 300,
                    kind: OpKind::WLO,
                    reg: 0x43,
                    val: 0x21,
                },
                Op {
                    before: 300,
                    kind: OpKind::WLO,
                    reg: 0x41,
                    val: 0x10,
                },
                Op {
                    before: 300,
                    kind: OpKind::WLO,
                    reg: 0x4a,
                    val: 0x03,
                },
                Op {
                    before: 500,
                    kind: OpKind::RDREG,
                    reg: 0x41,
                    val: 0,
                },
            ];
            ops
        }),
        ("multi", 2000, {
            let mut ops = vec![];
            voice(
                &mut ops,
                1,
                0,
                0x6000,
                0x7000,
                0x6000,
                0x0400,
                0x04 | 0x08,
                0xF000,
                0x00,
                0x01,
            );
            voice(
                &mut ops, 1, 1, 0x8000, 0x9000, 0x8000, 0x0600, 0x08, 0xC000, 0xff, 0x01,
            );
            voice(
                &mut ops,
                50,
                2,
                0xA000,
                0xB000,
                0xA000,
                0x0200,
                0x01 | 0x08,
                0xE800,
                0x40,
                0x01,
            );
            voice_full(
                &mut ops, 100, 31, 0x10000, 0x10800, 0x10000, 0x0400, 0x04, 0xF800, 0x7f, 0x01, 0,
                0, 0, 1,
            );
            ops.push(Op {
                before: 800,
                kind: OpKind::W16,
                reg: 0x4f,
                val: 1,
            });
            ops.push(Op {
                before: 800,
                kind: OpKind::WHI,
                reg: 0x10,
                val: 0x0f00,
            });
            ops
        }),
        ("voices24", 2000, {
            let mut ops = vec![];
            ops.push(Op {
                before: 1,
                kind: OpKind::WHI,
                reg: 0x0e,
                val: (23 << 8) as u16,
            });
            voice(
                &mut ops,
                1,
                0,
                0x1000,
                0x1400,
                0x1000,
                0x0400,
                0x04 | 0x08,
                0xF000,
                0x50,
                0x01,
            );
            voice(
                &mut ops, 1, 23, 0x2000, 0x2400, 0x2000, 0x0300, 0x08, 0xF000, 0xb0, 0x01,
            );
            ops
        }),
    ];

    let mut pass_count = 0;
    let mut fail_count = 0;

    for (name, n, ops) in scenarios {
        if run_scenario(name, n, ops) {
            pass_count += 1;
        } else {
            fail_count += 1;
        }
    }

    // Write metrics JSON
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let metrics_path = PathBuf::from(manifest).join("../../metrics/ics2115.json");
    let json = format!(
        "{{\"pass\": {}, \"fail\": {}, \"total\": 9}}",
        pass_count, fail_count
    );
    fs::write(&metrics_path, &json).unwrap_or_else(|e| panic!("Cannot write metrics: {}", e));

    assert_eq!(fail_count, 0, "{} scenarios failed", fail_count);
}
