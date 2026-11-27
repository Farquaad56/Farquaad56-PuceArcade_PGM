//! Construction des régions mémoire à partir d'un romset.
//! spec: docs/spec/04 §Sémantique des opérations

use crate::error::CartError;
use crate::romset::{Load, Op, RegionDef, RomSetDef};
use crate::source::FileSource;
use pgm_common::crc32_bytes;

#[derive(Clone, Debug, Default)]
pub struct Regions {
    pub maincpu: Vec<u8>,
    pub igs023: Vec<u8>,
    pub sprcol: Vec<u8>,
    pub sprmask: Vec<u8>,
    pub ics: Vec<u8>,
    pub sram: Option<Vec<u8>>,
    pub prot: Option<Vec<u8>>,
    pub user1: Option<Vec<u8>>,
    pub igs022: Option<Vec<u8>>,
}

/// Fichier « courant » d'une région (pour Continue / Ignore).
struct Current {
    name: String,
    data: Vec<u8>,
    pos: usize,
    kind: Load,
}

fn check(region: &[u8], rname: &str, offset: usize, size: usize) -> Result<(), CartError> {
    if offset + size > region.len() {
        return Err(CartError::OutOfRegion {
            region: rname.to_string(),
            offset: offset as u32,
            size: size as u32,
        });
    }
    Ok(())
}

fn read_into(
    region: &mut [u8],
    rname: &str,
    cur: &mut Current,
    offset: usize,
    size: usize,
) -> Result<(), CartError> {
    check(region, rname, offset, size)?;
    match cur.kind {
        Load::Byte => {
            if cur.pos + size > cur.data.len() {
                return Err(CartError::BadSize {
                    file: cur.name.clone(),
                    expected: (cur.pos + size) as u32,
                    actual: cur.data.len() as u32,
                });
            }
            region[offset..offset + size].copy_from_slice(&cur.data[cur.pos..cur.pos + size]);
            cur.pos += size;
        }
        Load::Byte16 => {
            if cur.pos + size > cur.data.len() {
                return Err(CartError::BadSize {
                    file: cur.name.clone(),
                    expected: (cur.pos + size) as u32,
                    actual: cur.data.len() as u32,
                });
            }
            for i in 0..size {
                region[offset + 2 * i] = cur.data[cur.pos + i];
            }
            cur.pos += size;
        }
        // spec: docs/spec/04 §Sémantique — `size` est en OCTETS (ROM_LOAD16_WORD_SWAP de MAME)
        Load::Word16Swap => {
            if cur.pos + size > cur.data.len() {
                return Err(CartError::BadSize {
                    file: cur.name.clone(),
                    expected: (cur.pos + size) as u32,
                    actual: cur.data.len() as u32,
                });
            }
            for i in 0..size / 2 {
                region[offset + 2 * i] = cur.data[cur.pos + 2 * i + 1];
                region[offset + 2 * i + 1] = cur.data[cur.pos + 2 * i];
            }
            cur.pos += size;
        }
    }
    Ok(())
}

fn build_region(
    rdef: &RegionDef,
    src: &dyn FileSource,
    allow_bad_crc: bool,
    bios: u8,
) -> Result<Vec<u8>, CartError> {
    let mut region = vec![rdef.fill; rdef.size as usize];
    let mut cur: Option<Current> = None;

    for op in rdef.ops {
        match *op {
            Op::Load {
                kind,
                file,
                offset,
                size,
                crc,
                bios: load_bios,
            } => {
                // BIOS selection: skip if this Load is for a different BIOS version.
                if load_bios != 0xFF && load_bios != bios {
                    continue;
                }

                let data = src.fetch(file, crc)?;
                let got_crc = crc32_bytes(&data);
                if got_crc != crc && !allow_bad_crc {
                    return Err(CartError::BadCrc {
                        file: file.to_string(),
                        expected: crc,
                        actual: got_crc,
                    });
                }

                let mut c = Current {
                    name: file.to_string(),
                    data,
                    pos: 0,
                    kind,
                };
                read_into(
                    &mut region,
                    rdef.name,
                    &mut c,
                    offset as usize,
                    size as usize,
                )?;
                cur = Some(c);
            }
            Op::Continue { offset, size } => {
                let c = cur.as_mut().ok_or_else(|| CartError::OutOfRegion {
                    region: rdef.name.to_string(),
                    offset,
                    size: 0,
                })?;
                read_into(&mut region, rdef.name, c, offset as usize, size as usize)?;
            }
            Op::Ignore { size } => {
                if let Some(c) = cur.as_mut() {
                    c.pos += size as usize;
                }
            }
            Op::NoDump { .. } => {
                // No bytes loaded; region stays at fill value.
            }
        }
    }

    Ok(region)
}

pub fn build_regions(
    def: &RomSetDef,
    src: &dyn FileSource,
    allow_bad_crc: bool,
    bios: u8,
) -> Result<Regions, CartError> {
    let mut regions = Regions::default();

    for rdef in def.regions {
        let data = build_region(rdef, src, allow_bad_crc, bios)?;
        match rdef.name {
            "maincpu" => regions.maincpu = data,
            "igs023" => regions.igs023 = data,
            "sprcol" | "igs023:sprcol" => regions.sprcol = data,
            "sprmask" | "igs023:sprmask" => regions.sprmask = data,
            "ics" => regions.ics = data,
            "sram" => regions.sram = Some(data),
            "prot" => regions.prot = Some(data),
            "user1" => regions.user1 = Some(data),
            "igs022" => regions.igs022 = Some(data),
            _ => {}
        }
    }

    Ok(regions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::romset::{Op, RegionDef, RomSetDef};
    use std::collections::BTreeMap;

    /// In-memory FileSource for testing.
    #[derive(Debug)]
    struct MemSource {
        files: BTreeMap<String, Vec<u8>>,
    }

    impl MemSource {
        fn new() -> Self {
            MemSource {
                files: BTreeMap::new(),
            }
        }

        fn add(&mut self, name: &str, data: &[u8]) {
            self.files.insert(name.to_string(), data.to_vec());
        }
    }

    impl FileSource for MemSource {
        fn fetch(&self, file: &str, _crc: u32) -> Result<Vec<u8>, CartError> {
            match self.files.get(file) {
                Some(data) => Ok(data.clone()),
                None => Err(CartError::MissingFile {
                    game: String::new(),
                    file: file.to_string(),
                }),
            }
        }
        fn contains(&self, file: &str, _crc: u32) -> bool {
            self.files.contains_key(file)
        }
    }

    fn make_region(name: &str, size: u32, fill: u8, ops: Vec<Op>) -> RegionDef {
        let name_static = Box::leak(name.to_string().into_boxed_str());
        RegionDef {
            name: name_static,
            size,
            fill,
            ops: Box::leak(ops.into_boxed_slice()),
        }
    }

    fn make_romset(name: &str, regions: Vec<RegionDef>) -> &'static RomSetDef {
        let name_static = Box::leak(name.to_string().into_boxed_str());
        let regions_static = Box::leak(regions.into_boxed_slice());
        let r = Box::new(RomSetDef {
            name: name_static,
            regions: regions_static,
        });
        Box::leak(r)
    }

    #[test]
    fn load_byte_basic() {
        let mut src = MemSource::new();
        src.add("rom.bin", &[1, 2, 3, 4]);

        let region_def = make_region(
            "maincpu",
            8,
            0,
            vec![Op::Load {
                kind: Load::Byte,
                file: "rom.bin",
                offset: 0,
                size: 4,
                crc: 0,
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![region_def]);
        let regions = build_regions(romset, &src, true, 0).unwrap();
        assert_eq!(regions.maincpu, vec![1, 2, 3, 4, 0, 0, 0, 0]);
    }

    #[test]
    fn load_byte16() {
        let mut src = MemSource::new();
        src.add("rom.bin", &[1, 2]);

        let region_def = make_region(
            "maincpu",
            4,
            0,
            vec![Op::Load {
                kind: Load::Byte16,
                file: "rom.bin",
                offset: 1,
                size: 2,
                crc: 0,
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![region_def]);
        let regions = build_regions(romset, &src, true, 0).unwrap();
        // Byte16: r[offset + 2i] = f[i], so at offset 1: r[1]=1, r[3]=2
        assert_eq!(regions.maincpu, vec![0, 1, 0, 2]);
    }

    #[test]
    fn load_word16_swap() {
        let mut src = MemSource::new();
        src.add("rom.bin", &[0x11, 0x22, 0x33, 0x44]);

        let region_def = make_region(
            "maincpu",
            4,
            0,
            vec![Op::Load {
                kind: Load::Word16Swap,
                file: "rom.bin",
                offset: 0,
                size: 4, // 4 octets = 2 mots
                crc: 0,
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![region_def]);
        let regions = build_regions(romset, &src, true, 0).unwrap();
        // Word16Swap: r[2i]=f[2i+1], r[2i+1]=f[2i] -> [0x22, 0x11, 0x44, 0x33]
        assert_eq!(regions.maincpu, vec![0x22, 0x11, 0x44, 0x33]);
    }

    #[test]
    fn bios_selection() {
        let mut src = MemSource::new();
        src.add("bios0.bin", &[1, 1, 1, 1]);
        src.add("bios1.bin", &[2, 2, 2, 2]);

        // Two Load ops at same offset with different bios values.
        let region_def = make_region(
            "maincpu",
            4,
            0,
            vec![
                Op::Load {
                    kind: Load::Byte,
                    file: "bios0.bin",
                    offset: 0,
                    size: 4,
                    crc: 0,
                    bios: 0,
                },
                Op::Load {
                    kind: Load::Byte,
                    file: "bios1.bin",
                    offset: 0,
                    size: 4,
                    crc: 0,
                    bios: 1,
                },
            ],
        );

        let romset = make_romset("test", vec![region_def]);

        // Request bios=1 -> should load bios1.bin only.
        let regions = build_regions(romset, &src, true, 1).unwrap();
        assert_eq!(regions.maincpu, vec![2, 2, 2, 2]);

        // Request bios=0 -> should load bios0.bin only.
        let regions = build_regions(romset, &src, true, 0).unwrap();
        assert_eq!(regions.maincpu, vec![1, 1, 1, 1]);
    }

    #[test]
    fn bad_crc_error() {
        let mut src = MemSource::new();
        src.add("rom.bin", &[1, 2, 3]);

        // CRC doesn't match actual data.
        let region_def = make_region(
            "maincpu",
            4,
            0,
            vec![Op::Load {
                kind: Load::Byte,
                file: "rom.bin",
                offset: 0,
                size: 3,
                crc: 0xDEADBEEF, // Wrong CRC.
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![region_def]);
        let result = build_regions(romset, &src, false, 0);
        assert!(matches!(result, Err(CartError::BadCrc { .. })));
    }

    #[test]
    fn allow_bad_crc() {
        let mut src = MemSource::new();
        src.add("rom.bin", &[1, 2, 3]);

        let region_def = make_region(
            "maincpu",
            4,
            0,
            vec![Op::Load {
                kind: Load::Byte,
                file: "rom.bin",
                offset: 0,
                size: 3,
                crc: 0xDEADBEEF, // Wrong CRC but allowed.
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![region_def]);
        let result = build_regions(romset, &src, true, 0);
        assert!(result.is_ok());
    }

    #[test]
    fn bad_size_error() {
        let mut src = MemSource::new();
        src.add("rom.bin", &[1, 2]); // Only 2 bytes.

        let region_def = make_region(
            "maincpu",
            4,
            0,
            vec![Op::Load {
                kind: Load::Byte,
                file: "rom.bin",
                offset: 0,
                size: 4, // Request 4 bytes but only 2 available.
                crc: 0,
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![region_def]);
        let result = build_regions(romset, &src, true, 0);
        assert!(matches!(result, Err(CartError::BadSize { .. })));
    }

    #[test]
    fn out_of_region_error() {
        let mut src = MemSource::new();
        src.add("rom.bin", &[1, 2, 3, 4]);

        // Region is only 4 bytes but we try to write at offset 8.
        let region_def = make_region(
            "maincpu",
            4,
            0,
            vec![Op::Load {
                kind: Load::Byte,
                file: "rom.bin",
                offset: 8,
                size: 4,
                crc: 0,
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![region_def]);
        let result = build_regions(romset, &src, true, 0);
        assert!(matches!(result, Err(CartError::OutOfRegion { .. })));
    }

    #[test]
    fn continue_op() {
        let mut src = MemSource::new();
        // File has 12 bytes: first 4 loaded at offset 0, next 4 via Continue at offset 8.
        src.add("rom.bin", &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);

        let region_def = make_region(
            "maincpu",
            12,
            0,
            vec![
                Op::Load {
                    kind: Load::Byte,
                    file: "rom.bin",
                    offset: 0,
                    size: 4,
                    crc: 0,
                    bios: 0xFF,
                },
                Op::Continue { offset: 8, size: 4 },
            ],
        );

        let romset = make_romset("test", vec![region_def]);
        let regions = build_regions(romset, &src, true, 0).unwrap();
        // Load writes bytes 0-3 at region[0..4], Continue reads next 4 (bytes 4-7) and writes at region[8..12].
        assert_eq!(regions.maincpu, vec![1, 2, 3, 4, 0, 0, 0, 0, 5, 6, 7, 8]);
    }

    #[test]
    fn ignore_op() {
        let mut src = MemSource::new();
        src.add("rom.bin", &[1, 2, 3, 4, 5, 6]);

        // Load 2 bytes, skip 2, load 2 more.
        let region_def = make_region(
            "maincpu",
            4,
            0,
            vec![
                Op::Load {
                    kind: Load::Byte,
                    file: "rom.bin",
                    offset: 0,
                    size: 2,
                    crc: 0,
                    bios: 0xFF,
                },
                Op::Ignore { size: 2 },
                Op::Continue { offset: 2, size: 2 },
            ],
        );

        let romset = make_romset("test", vec![region_def]);
        let regions = build_regions(romset, &src, true, 0).unwrap();
        // Load writes [1,2] at region[0..2], Ignore skips bytes 2-3 of file, Continue reads bytes 4-5 and writes at region[2..4].
        assert_eq!(regions.maincpu, vec![1, 2, 5, 6]);
    }

    #[test]
    fn nodump_op() {
        let src = MemSource::new();

        // NoDump doesn't load any bytes; region stays at fill value.
        let region_def = make_region("prot", 16, 0xFF, vec![Op::NoDump { file: "prot.bin" }]);

        let romset = make_romset("test", vec![region_def]);
        let regions = build_regions(romset, &src, true, 0).unwrap();
        assert!(regions.prot.is_some());
        assert_eq!(regions.prot.as_ref().unwrap(), &vec![0xFF; 16]);
    }

    #[test]
    fn multiple_regions() {
        let mut src = MemSource::new();
        src.add("cpu.bin", &[1, 2, 3, 4]);
        src.add("gfx.bin", &[5, 6, 7, 8]);

        let cpu_def = make_region(
            "maincpu",
            4,
            0,
            vec![Op::Load {
                kind: Load::Byte,
                file: "cpu.bin",
                offset: 0,
                size: 4,
                crc: 0,
                bios: 0xFF,
            }],
        );
        let gfx_def = make_region(
            "igs023",
            4,
            0,
            vec![Op::Load {
                kind: Load::Byte,
                file: "gfx.bin",
                offset: 0,
                size: 4,
                crc: 0,
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![cpu_def, gfx_def]);
        let regions = build_regions(romset, &src, true, 0).unwrap();
        assert_eq!(regions.maincpu, vec![1, 2, 3, 4]);
        assert_eq!(regions.igs023, vec![5, 6, 7, 8]);
    }

    #[test]
    fn sram_region() {
        let mut src = MemSource::new();
        src.add("sram.bin", &[10, 20, 30, 40]);

        let sram_def = make_region(
            "sram",
            4,
            0,
            vec![Op::Load {
                kind: Load::Byte,
                file: "sram.bin",
                offset: 0,
                size: 4,
                crc: 0,
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![sram_def]);
        let regions = build_regions(romset, &src, true, 0).unwrap();
        assert!(regions.sram.is_some());
        assert_eq!(regions.sram.as_ref().unwrap(), &vec![10, 20, 30, 40]);
    }

    #[test]
    fn word16_swap_bad_size() {
        let mut src = MemSource::new();
        // Word16Swap : 4 octets demandés, 3 fournis.
        src.add("rom.bin", &[1, 2, 3]);

        let region_def = make_region(
            "maincpu",
            4,
            0,
            vec![Op::Load {
                kind: Load::Word16Swap,
                file: "rom.bin",
                offset: 0,
                size: 4, // 4 octets demandés.
                crc: 0,
                bios: 0xFF,
            }],
        );

        let romset = make_romset("test", vec![region_def]);
        let result = build_regions(romset, &src, true, 0);
        assert!(matches!(result, Err(CartError::BadSize { .. })));
    }
}
