use log::*;
use serde::Deserialize;
use serde::Serialize;

use crate::{Rom, cartridge::Mapper};

const UNMIRRORED_MASK: usize = 0x7FFF;
const MIRRORED_MASK: usize = 0x3FFF;

const SIXTEEN_KB: usize = 0x4000;

#[derive(Serialize, Deserialize, Copy, Clone)]
pub struct Cnrom {
    mirrored: bool,
    use_chr_ram: bool,
    chr_rom_offset: usize,
}

impl Cnrom {
    pub fn new(prg_rom_size: usize, use_chr_ram: bool) -> Cnrom {
        Cnrom {
            mirrored: prg_rom_size <= SIXTEEN_KB,
            use_chr_ram,
            chr_rom_offset: 0,
        }
    }
}

impl Mapper for Cnrom {
    fn ld_prg(&self, address: u16, rom: &Rom) -> u8 {
        if address < 0x8000 {
            info!("Attempt to read from cnrom {:X}", address);
            0
        } else if self.mirrored {
            rom.from_prg_rom(address as usize & MIRRORED_MASK)
        } else {
            rom.from_prg_rom(address as usize & UNMIRRORED_MASK)
        }
    }

    fn store_prg(&mut self, address: u16, val: u8, _rom: &mut Rom) {
        if address < 0x8000 {
            info!(
                "Attempted to write to addr {:X} with val {:X}",
                address, val
            );
        } else {
            // Cnrom only supports 3 bit wide registers for selecting banks
            self.chr_rom_offset = ((val as usize) & 0b11) * 0x2000;
        }
    }

    fn ld_chr(&self, address: u16, rom: &Rom) -> u8 {
        if self.use_chr_ram {
            rom.from_chr_ram(address as usize)
        } else {
            rom.from_chr_rom(self.chr_rom_offset + address as usize)
        }
    }

    fn store_chr(&mut self, address: u16, val: u8, rom: &mut Rom) {
        if self.use_chr_ram {
            rom.put_chr_ram(address as usize, val);
        } else {
            info!(
                "Attempt to store to cnrom address {:X} val {}",
                address, val
            );
        }
    }

    fn reset(&mut self) {
        self.chr_rom_offset = 0;
    }
}
