use anyhow::Result;
use log::Level;
use log::log_enabled;
use nom::Parser;
use nom::bytes::complete::tag;
use nom::bytes::complete::take;
use nom::combinator::cond;
use nom::number::be_u8;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use thiserror::Error;

const PRG_ROM_PAGE_SIZE: usize = 16384;
const PRG_RAM_PAGE_SIZE: usize = 8192;
const CHR_ROM_PAGE_SIZE: usize = 8192;
const CHR_RAM_PAGE_SIZE: usize = 8192;
const TRAINER_LEN: usize = 512;

#[derive(Debug, Error)]
pub enum LoadRomError {
    #[error("Rom not supported: {0}")]
    Unsupported(String),
    #[error("Parse error: invalid rom")]
    ParseError,
}

// Almost no roms use flag10, as such pulled as u8
pub struct Header {
    pub rom_type: RomType,
    pub mapper: u8,
    pub screen: ScreenMode,
    pub save_ram: bool,
    vs_unisystem: bool,
    playchoice10: bool,
    pub region: Region,
    flag10: u8,
}

impl fmt::Debug for Header {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Header:\n\
             Type-{:?}, Mapper-{}, ScreenMode-{:?}, SRAM-{}\n\
             VS Unisystem-{}, Playchoice10-{}, Region-{:?}, flag10-{}\n",
            self.rom_type,
            self.mapper,
            self.screen,
            self.save_ram,
            self.vs_unisystem,
            self.playchoice10,
            self.region,
            self.flag10
        )
    }
}

pub struct PrgRom(Vec<u8>);
pub struct PrgRam(Vec<u8>);
pub struct ChrRom(Vec<u8>);
pub struct ChrRam(Vec<u8>);

pub struct Rom {
    prg_rom: PrgRom,
    prg_ram: PrgRam,
    chr_rom: ChrRom,
    chr_ram: ChrRam,
    prg_ram_size: usize,
    pub header: Header,
}

impl Rom {
    pub fn fill_prg_ram(&mut self) {
        self.prg_ram.0 = vec![0u8; self.prg_ram_size];
    }

    pub fn chr_ram_empty(&self) -> bool {
        self.chr_ram.0.is_empty()
    }

    pub fn prg_rom_len(&self) -> usize {
        self.prg_rom.0.len()
    }

    pub fn clone_chr_ram(&self) -> Vec<u8> {
        self.chr_ram.0.clone()
    }

    pub fn from_prg_rom(&self, addr: usize) -> u8 {
        self.prg_rom.0[addr]
    }

    pub fn from_prg_ram(&self, addr: usize) -> u8 {
        self.prg_ram.0[addr]
    }

    pub fn from_chr_ram(&self, addr: usize) -> u8 {
        self.chr_ram.0[addr]
    }

    pub fn from_chr_rom(&self, addr: usize) -> u8 {
        self.chr_rom.0[addr]
    }

    pub fn put_chr_ram(&mut self, addr: usize, val: u8) {
        self.chr_ram.0[addr] = val;
    }

    pub fn put_prg_ram(&mut self, addr: usize, val: u8) {
        self.prg_ram.0[addr] = val;
    }
}

impl TryFrom<&[u8]> for Rom {
    type Error = anyhow::Error;

    fn try_from(bytes: &[u8]) -> Result<Self> {
        let (
            rest,
            (_, prg_pgs, chr_pgs, flag6, flag7, prg_ram_pgs, flag9, flag10, _),
        ) = (
            tag(&b"NES\x1A"[..]),
            be_u8(),
            be_u8(),
            be_u8(),
            be_u8(),
            be_u8(),
            be_u8(),
            be_u8(),
            take(5usize),
        )
            .parse(bytes)
            .map_err(|e: nom::Err<nom::error::Error<&[u8]>>| {
                log::debug!("Nom parse error message {}", e);
                LoadRomError::ParseError
            })?;

        let (_, (_, prg_rom, chr_rom)) = (
            cond((flag6 & 0b100) != 0, take(TRAINER_LEN)),
            take(prg_pgs as usize * PRG_ROM_PAGE_SIZE),
            take(chr_pgs as usize * CHR_ROM_PAGE_SIZE),
        )
            .parse(rest)
            .map_err(|e: nom::Err<nom::error::Error<&[u8]>>| {
                log::debug!("Nom parse error message {}", e);
                LoadRomError::ParseError
            })?;

        let rom = Rom {
            header: Header {
                mapper: flag7 & 0xF0 | ((flag6 & 0xF0) >> 4),
                screen: if flag6 & 0b1000 != 0 {
                    ScreenMode::FourScreen
                } else if flag6 & 0b01 == 1 {
                    ScreenMode::Vertical
                } else {
                    ScreenMode::Horizontal
                },
                save_ram: flag6 & 0b10 != 0,
                vs_unisystem: flag7 & 0b01 == 1,
                playchoice10: flag7 & 0b10 != 0,
                region: if flag9 & 0b01 == 1 {
                    Region::PAL
                } else {
                    Region::NTSC
                },
                flag10,
                rom_type: if flag7 & 0b1100 == 0b1000 {
                    RomType::Nes2
                } else {
                    RomType::INes
                },
            },
            prg_rom: PrgRom(prg_rom.into()),
            chr_rom: ChrRom(chr_rom.into()),
            prg_ram_size: if prg_ram_pgs != 0 {
                PRG_RAM_PAGE_SIZE * prg_ram_pgs as usize
            } else {
                PRG_RAM_PAGE_SIZE
            },
            prg_ram: PrgRam(Vec::new()),
            chr_ram: if chr_pgs == 0 {
                ChrRam(vec![0; CHR_RAM_PAGE_SIZE])
            } else {
                ChrRam(Vec::new())
            },
        };

        if log_enabled!(Level::Warn) && rom.header.rom_type == RomType::Nes2 {
            println!("Warning! Unsupported rom type NES2.0!");
        }
        if rom.header.region == Region::PAL {
            return Err(LoadRomError::Unsupported(
                "Unsupported region PAL!".to_string(),
            )
            .into());
        }

        Ok(rom)
    }
}

impl fmt::Debug for Rom {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{:?}\
             Prg Rom Size (kb) {}\n\
             Prg Ram Size (kb) {}\n\
             Chr Rom Size (kb) {}\n\
             Chr Ram Size (kb) {}",
            self.header,
            self.prg_rom.0.len() / 1024,
            self.prg_ram_size / 1024,
            self.chr_rom.0.len() / 1024,
            self.chr_ram.0.len() / 1024,
        )
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ScreenMode {
    FourScreen,
    Vertical,
    Horizontal,
    OneScreenSwap(ScreenBank),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ScreenBank {
    Lower,
    Upper,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RomType {
    INes,
    Nes2,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Region {
    NTSC,
    PAL,
}
