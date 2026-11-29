use crate::{Rom, cartridge::Mapper};
use log::*;
use serde::Deserialize;
use serde::Serialize;

const UNMIRRORED_MASK: usize = 0x7FFF;
const MIRRORED_MASK: usize = 0x3FFF;
const NROM_PRG_ROM_START: u16 = 0x8000;

const SIXTEEN_KB: usize = 0x4000;

#[derive(Serialize, Deserialize, Copy, Clone)]
pub struct Nrom {
    mirrored: bool,
    use_chr_ram: bool,
}

impl Mapper for Nrom {
    fn ld_prg(&self, address: u16, rom: &Rom) -> u8 {
        if address < NROM_PRG_ROM_START {
            info!("Attempt to read from nrom {:X}", address);
            0
        } else if self.mirrored {
            rom.from_prg_rom(address as usize & MIRRORED_MASK)
        } else {
            rom.from_prg_rom(address as usize & UNMIRRORED_MASK)
        }
    }

    fn store_prg(&mut self, address: u16, val: u8, _rom: &mut Rom) {
        info!(
            "Attempt to write to nrom address {:X}, val {}",
            address, val
        );
    }

    fn ld_chr(&self, address: u16, rom: &Rom) -> u8 {
        if self.use_chr_ram {
            rom.from_chr_ram(address as usize)
        } else {
            rom.from_chr_rom(address as usize)
        }
    }

    fn store_chr(&mut self, address: u16, val: u8, rom: &mut Rom) {
        if self.use_chr_ram {
            rom.put_chr_ram(address as usize, val);
        } else {
            info!("Attempt to store to nrom address {:X} val {}", address, val);
        }
    }
}

impl Nrom {
    pub fn new(prg_rom_size: usize, use_chr_ram: bool) -> Nrom {
        Nrom {
            mirrored: prg_rom_size <= SIXTEEN_KB,
            use_chr_ram,
        }
    }
}
