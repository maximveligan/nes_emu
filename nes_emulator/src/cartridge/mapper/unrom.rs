use crate::{Rom, cartridge::Mapper};
use log::*;
use serde::Deserialize;
use serde::Serialize;

const SIXTEEN_KB: usize = 0x4000;

#[derive(Serialize, Deserialize, Copy, Clone)]
pub struct Unrom {
    last_page_start: usize,
    current_bank_offset: usize,
}

impl Unrom {
    pub fn new(last_page_start: usize) -> Unrom {
        Unrom {
            current_bank_offset: 0,
            last_page_start,
        }
    }
}

impl Mapper for Unrom {
    fn store_prg(&mut self, address: u16, val: u8, _rom: &mut Rom) {
        if address >= 0x8000 {
            let bank_select = (val & 0b111) as usize;
            self.current_bank_offset = bank_select * SIXTEEN_KB;
        } else {
            info!(
                "Writing to unmapped prg_rom address: {:X} val: {}",
                address, val
            );
        }
    }

    fn ld_prg(&self, address: u16, rom: &Rom) -> u8 {
        if address < 0x8000 {
            info!("Reading from unmapped prg_rom address: {:X}", address);
            0
        // Bank switched using 3 bits
        } else if address < 0xC000 {
            rom.from_prg_rom(
                self.current_bank_offset + (address as usize - 0x8000),
            )
        // Hard wired to last 16KB
        } else {
            rom.from_prg_rom((7 * SIXTEEN_KB) + (address as usize - 0xC000))
        }
    }

    fn ld_chr(&self, address: u16, rom: &Rom) -> u8 {
        rom.from_chr_ram(address as usize)
    }

    fn store_chr(&mut self, address: u16, val: u8, rom: &mut Rom) {
        rom.put_chr_ram(address as usize, val);
    }

    fn reset(&mut self) {
        self.current_bank_offset = 0;
    }
}
