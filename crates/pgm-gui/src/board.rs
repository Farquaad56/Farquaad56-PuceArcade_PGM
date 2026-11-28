//! `PgmBoard` : la machine PGM derrière le connecteur JAMMA (puce-jamma).
//! T501 (BoardInfo, trame, vidéo, son, entrées, DIP, NVRAM, savestates).

use pgm_cart::game::Game;
use pgm_cart::romset::GameInfo;

#[cfg(test)]
use pgm_cart::romset::find_game;
use puce_jamma::audio::AudioInfo;
use puce_jamma::board::{BoardInfo, JammaBoard};
use puce_jamma::dips::{DipBank, DipSetting, DipSwitch};
use puce_jamma::inputs::JammaInputs;
use puce_jamma::video::{Rotation, VideoInfo, VideoOut};

use crate::inputs::to_pgm_inputs;

/// Image visible du PGM. spec: docs/spec/02 §Écran — 448 × 224
pub const SCREEN_W: u32 = 448;
pub const SCREEN_H: u32 = 224;

pub struct PgmBoard {
    pub(crate) machine: pgm_core::Machine,
    info: BoardInfo,
    dsw: u8,
    /// Fichier NVRAM (`<saves>/<jeu>.nv`), relu au chargement et écrit à la fermeture.
    nv_path: Option<std::path::PathBuf>,
}

impl PgmBoard {
    /// Relie la NVRAM à un fichier : contenu relu s'il existe (0x20000 octets, format MAME),
    /// écrit à la fermeture et au reset.
    pub fn with_nvram(mut self, path: std::path::PathBuf) -> Self {
        if let Ok(d) = std::fs::read(&path) {
            if d.len() == 0x20000 {
                // Format MAME : mot k = fichier[2k] | (fichier[2k+1] << 8)
                for k in 0..0x10000 {
                    let lo = d[2 * k];
                    let hi = d[2 * k + 1];
                    self.machine.bus.write16(
                        0x800000 + (k as u32) * 2,
                        ((hi as u16) << 8) | (lo as u16),
                        true,
                        true,
                    );
                }
            }
        }
        self.nv_path = Some(path);
        self
    }

    /// Écrit la NVRAM sur disque.
    fn write_nvram(&mut self) {
        if let Some(p) = &self.nv_path {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            // Format MAME : mot k -> fichier[2k] (low), fichier[2k+1] (high)
            let mut data = vec![0u8; 0x20000];
            for k in 0..0x10000 {
                let word = self
                    .machine
                    .bus
                    .read16(0x800000 + (k as u32) * 2, true, true);
                data[2 * k] = (word & 0xFF) as u8;
                data[2 * k + 1] = ((word >> 8) & 0xFF) as u8;
            }
            let _ = std::fs::write(p, &data);
        }
    }
}

impl Drop for PgmBoard {
    fn drop(&mut self) {
        self.write_nvram();
    }
}

/// Description du jeu pour le frontal.
pub fn board_info(g: &GameInfo, dsw: u8) -> BoardInfo {
    let rotation = if g.rotation == 270 {
        Rotation::Rot270
    } else {
        Rotation::Rot0
    };
    let aspect = if rotation == Rotation::Rot0 {
        (4, 3)
    } else {
        (3, 4)
    };

    // Players : 2 pour les jeux Cave, 4 pour la machine "pgm"
    let players = if g.machine == "pgm_arm_type1_cave" {
        2
    } else {
        4
    };

    // Buttons : espgal=4, ddp3=3, autres=4
    let buttons = match g.name {
        "espgal" => 4,
        "ddp3" | "ddpdojblk" => 3,
        _ => 4,
    };

    // DIP switches : une seule banque SW1
    let dips = if g.input == "pgm" {
        vec![
            DipSwitch {
                bank: 0,
                mask: 0x01,
                label: "Test".into(),
                default: (dsw & 0x01) ^ 0x01,
                settings: vec![
                    DipSetting {
                        label: "Off".into(),
                        value: 0x01,
                    },
                    DipSetting {
                        label: "On".into(),
                        value: 0x00,
                    },
                ],
            },
            DipSwitch {
                bank: 0,
                mask: 0x02,
                label: "Music".into(),
                default: dsw & 0x02,
                settings: vec![
                    DipSetting {
                        label: "Off".into(),
                        value: 0x00,
                    },
                    DipSetting {
                        label: "On".into(),
                        value: 0x02,
                    },
                ],
            },
            DipSwitch {
                bank: 0,
                mask: 0x04,
                label: "Voice".into(),
                default: dsw & 0x04,
                settings: vec![
                    DipSetting {
                        label: "Off".into(),
                        value: 0x00,
                    },
                    DipSetting {
                        label: "On".into(),
                        value: 0x04,
                    },
                ],
            },
            DipSwitch {
                bank: 0,
                mask: 0x08,
                label: "Free".into(),
                default: (dsw & 0x08) ^ 0x08,
                settings: vec![
                    DipSetting {
                        label: "Off".into(),
                        value: 0x08,
                    },
                    DipSetting {
                        label: "On".into(),
                        value: 0x00,
                    },
                ],
            },
            DipSwitch {
                bank: 0,
                mask: 0x10,
                label: "Stop".into(),
                default: (dsw & 0x10) ^ 0x10,
                settings: vec![
                    DipSetting {
                        label: "Off".into(),
                        value: 0x10,
                    },
                    DipSetting {
                        label: "On".into(),
                        value: 0x00,
                    },
                ],
            },
            DipSwitch {
                bank: 0,
                mask: 0x80,
                label: "Debug".into(),
                default: (dsw & 0x80) ^ 0x80,
                settings: vec![
                    DipSetting {
                        label: "Off".into(),
                        value: 0x80,
                    },
                    DipSetting {
                        label: "On".into(),
                        value: 0x00,
                    },
                ],
            },
        ]
    } else {
        // espgal/ddp3 : Service Mode + Unknown pour les autres bits
        let mut switches = vec![DipSwitch {
            bank: 0,
            mask: 0x01,
            label: "Service Mode".into(),
            default: (dsw & 0x01) ^ 0x01,
            settings: vec![
                DipSetting {
                    label: "Off".into(),
                    value: 0x01,
                },
                DipSetting {
                    label: "On".into(),
                    value: 0x00,
                },
            ],
        }];
        for bit in [0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80] {
            switches.push(DipSwitch {
                bank: 0,
                mask: bit,
                label: "Unknown".into(),
                default: (dsw & bit) ^ bit,
                settings: vec![
                    DipSetting {
                        label: "Off".into(),
                        value: bit,
                    },
                    DipSetting {
                        label: "On".into(),
                        value: 0,
                    },
                ],
            });
        }
        switches
    };

    BoardInfo {
        system: "IGS PGM".into(),
        name: g.name.into(),
        title: g.title.into(),
        players,
        buttons,
        video: VideoInfo {
            width: SCREEN_W,
            height: SCREEN_H,
            refresh_hz: pgm_core::FRAME_HZ,
            aspect,
            rotation,
        },
        audio: AudioInfo {
            sample_rate: 33075.0,
            channels: 1,
        },
        dip_banks: vec![DipBank {
            name: "SW1".into(),
            default: dsw,
        }],
        dips,
        has_analog: false,
    }
}

impl PgmBoard {
    pub fn new(game: Game, rtc: pgm_cart::config::RtcDate) -> Result<PgmBoard, String> {
        let info = board_info(game.info, game.dsw);
        let machine = pgm_core::Machine::new(game, rtc)?;
        Ok(PgmBoard {
            machine,
            info,
            dsw: 0xFF,
            nv_path: None,
        })
    }
}

impl JammaBoard for PgmBoard {
    fn info(&self) -> &BoardInfo {
        &self.info
    }

    fn reset(&mut self) {
        let dips = self.dsw;
        self.machine.reset();
        self.machine.set_dsw(dips);
        // Écrit la NVRAM au reset (comme MAME)
        self.write_nvram();
    }

    fn run_frame(&mut self) {
        self.machine.run_frame();
    }

    fn frame_count(&self) -> u64 {
        self.machine.frame_count()
    }

    fn video(&self) -> VideoOut<'_> {
        VideoOut {
            info: self.info.video,
            pixels: &self.machine.framebuffer().pixels,
        }
    }

    /// PGM : haut-parleur mono à 33 075 Hz.
    fn take_audio(&mut self, out: &mut Vec<f32>) {
        let samples = self.machine.take_audio();
        out.extend_from_slice(&samples);
    }

    fn set_inputs(&mut self, inputs: &JammaInputs) {
        let pgm_inputs = to_pgm_inputs(inputs, self.dsw as u16);
        self.machine.set_inputs(pgm_inputs);
    }

    fn dips(&self) -> Vec<u8> {
        vec![self.dsw]
    }

    fn set_dips(&mut self, banks: &[u8]) {
        if let [dsw] = *banks {
            self.dsw = dsw;
            self.machine.set_dsw(dsw);
        }
    }

    fn save_state(&mut self) -> Vec<u8> {
        self.machine.save_state()
    }

    fn load_state(&mut self, data: &[u8]) -> Result<(), String> {
        self.machine.load_state(data)
    }

    fn debug(&mut self) -> Option<&mut dyn puce_jamma::debug::BoardDebug> {
        Some(self)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use pgm_cart::config::RtcDate;
    use pgm_cart::regions::Regions;

    /// Programme minimal : vecteurs de reset, boucle BRA.S *.
    pub(crate) fn synthetic_board() -> PgmBoard {
        let program: Vec<(u32, &[u8])> = vec![
            (0x000000, &[0x00, 0x82, 0x00, 0x00]), // SSP = 0x820000
            (0x000004, &[0x00, 0x00, 0x04, 0x00]), // PC = 0x400
            (0x400, &[0x60, 0xFE]),                // BRA.S * - boucle infinie
        ];

        let info = find_game("espgal").unwrap();

        // ROM maincpu : 0x600000 octets à zéro + programme
        let mut rom_data = vec![0u8; 0x600000];
        for (addr, bytes) in program {
            let start = addr as usize;
            rom_data[start..start + bytes.len()].copy_from_slice(bytes);
        }

        // Vecteurs du 68000 : SSP en 0x000000, PC en 0x000004
        rom_data[0] = 0x00;
        rom_data[1] = 0x82;
        rom_data[2] = 0x00;
        rom_data[3] = 0x00;
        // PC = 0x400 (programme principal)
        rom_data[4] = 0x00;
        rom_data[5] = 0x00;
        rom_data[6] = 0x04;
        rom_data[7] = 0x00;

        let regions = Regions {
            maincpu: rom_data,
            igs023: vec![0xFFu8; 0x20000], // tout transparent
            sprcol: {
                let mut v = vec![0u8; 0x100];
                v[8] = 0x01;
                v
            }, // pixel 0 valeur 1 (test T402)
            sprmask: {
                let mut v = vec![0xFFu8; 0x100];
                v[0] = 0x10;
                v[1] = 0x00;
                v[2] = 0x00;
                v[3] = 0x00;
                v[4] = 0xFE;
                v
            }, // test T402
            ics: vec![0u8; 0x1000],
            sram: None,
            prot: None,
            user1: None,
            igs022: None,
        };

        let game = Game {
            info,
            regions,
            dsw: 0xFF,
        };

        PgmBoard::new(game, RtcDate::default()).unwrap()
    }

    #[test]
    fn board_info_espgal() {
        let info = find_game("espgal").unwrap();
        let b = board_info(info, 0xFF);

        assert_eq!(b.system, "IGS PGM");
        assert_eq!(b.name, "espgal");
        assert_eq!(b.players, 2);
        assert_eq!(b.buttons, 4);
        assert_eq!(b.video.width, 448);
        assert_eq!(b.video.height, 224);
        assert_eq!(b.video.rotation, Rotation::Rot270);
        assert_eq!(b.video.aspect, (3, 4));
        assert!((b.video.refresh_hz - pgm_core::FRAME_HZ).abs() < 1e-9);
        assert_eq!(b.audio.sample_rate, 33075.0);
        assert_eq!(b.audio.channels, 1);
        assert_eq!(b.dip_banks.len(), 1);
        assert_eq!(b.dip_banks[0].name, "SW1");
        assert_eq!(b.dip_banks[0].default, 0xFF);
        assert_eq!(b.dips.len(), 8); // Service Mode + 7 Unknown
    }

    #[test]
    fn board_info_orlegend() {
        let info = find_game("orlegend").unwrap();
        let b = board_info(info, 0xFF);

        assert_eq!(b.video.rotation, Rotation::Rot0);
        assert_eq!(b.video.aspect, (4, 3));
        assert_eq!(b.players, 4);
    }

    #[test]
    fn frames_video_and_audio() {
        let mut b = synthetic_board();
        b.run_frame();
        b.run_frame();

        assert_eq!(b.frame_count(), 2);
        assert_eq!(b.video().pixels.len(), 100_352); // 448 * 224

        let mut audio = Vec::new();
        b.take_audio(&mut audio);
        // 2 frames * ~559 samples/frame = ~1118 samples
        assert_eq!(audio.len(), 1118);
    }

    #[test]
    fn dips_round_trip() {
        let mut b = synthetic_board();
        b.set_dips(&[0xFE]);
        assert_eq!(b.dips(), vec![0xFE]);
        // DSW port reads the value (active low, so 0xFE -> bits set)
        assert_eq!(b.machine.bus.read16(0xC08006, true, true), 0x00FE);
    }

    #[test]
    fn nvram_load_and_save() {
        let dir = std::env::temp_dir().join(format!("pgm_nv_{}", std::process::id()));
        let path = dir.join("jeu.nv");
        std::fs::create_dir_all(&dir).unwrap();

        // Write NVRAM file with known value at word 0x1C00 (byte offset 0x3800)
        let mut data = vec![0u8; 0x20000];
        data[0x3800] = 0x34; // low byte of 0x1234
        data[0x3801] = 0x12; // high byte of 0x1234
        std::fs::write(&path, &data).unwrap();

        let program: Vec<(u32, &[u8])> = vec![
            (0x000000, &[0x00, 0x82, 0x00, 0x00]),
            (0x000004, &[0x00, 0x00, 0x04, 0x00]),
            (0x400, &[0x60, 0xFE]),
        ];

        let info = find_game("espgal").unwrap();

        // ROM maincpu : 0x600000 octets à zéro + programme
        let mut rom_data = vec![0u8; 0x600000];
        for (addr, bytes) in program {
            let start = addr as usize;
            rom_data[start..start + bytes.len()].copy_from_slice(bytes);
        }

        // Vecteurs du 68000 : SSP en 0x000000, PC en 0x000004
        rom_data[0] = 0x00;
        rom_data[1] = 0x82;
        rom_data[2] = 0x00;
        rom_data[3] = 0x00;
        // PC = 0x400 (programme principal)
        rom_data[4] = 0x00;
        rom_data[5] = 0x00;
        rom_data[6] = 0x04;
        rom_data[7] = 0x00;

        let regions = Regions {
            maincpu: rom_data,
            igs023: vec![0xFFu8; 0x20000], // tout transparent
            sprcol: {
                let mut v = vec![0u8; 0x100];
                v[8] = 0x01;
                v
            }, // pixel 0 valeur 1 (test T402)
            sprmask: {
                let mut v = vec![0xFFu8; 0x100];
                v[0] = 0x10;
                v[1] = 0x00;
                v[2] = 0x00;
                v[3] = 0x00;
                v[4] = 0xFE;
                v
            }, // test T402
            ics: vec![0u8; 0x1000],
            sram: None,
            prot: None,
            user1: None,
            igs022: None,
        };

        let game = Game {
            info,
            regions,
            dsw: 0xFF,
        };

        // Load board with NVRAM file
        let mut b = PgmBoard::new(game, RtcDate::default()).unwrap();
        b = b.with_nvram(path.clone());

        // Verify RAM was loaded from NVRAM file (word 0x1C00 should be 0x1234)
        assert_eq!(b.machine.bus.read16(0x803800, true, true), 0x1234);

        // Modify RAM and drop board to write back NVRAM
        b.machine.bus.write16(0x803800, 0xABCD, true, true);
        drop(b);

        // Verify file was written with modified value
        let saved = std::fs::read(&path).unwrap();
        assert_eq!(saved[0x3800], 0xCD); // low byte of 0xABCD
        assert_eq!(saved[0x3801], 0xAB); // high byte of 0xABCD

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn savestate_through_the_board() {
        let mut b = synthetic_board();
        b.run_frame();
        let s = b.save_state();

        for _ in 0..10 {
            b.run_frame();
        }
        let crc = b.machine.framebuffer().crc32();

        b.load_state(&s).unwrap();
        for _ in 0..10 {
            b.run_frame();
        }
        assert_eq!(b.machine.framebuffer().crc32(), crc);
    }
}
