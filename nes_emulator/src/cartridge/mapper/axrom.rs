// BattleToads and Double Dragon boot and show intro screen,
// but then hang indefinitely. Almost certainly timing issues, as this mapper is
// very simple. Marble Madness works fine.

use crate::cartridge::Rom;
use crate::cartridge::mapper::Mapper;
use crate::cartridge::rom::{ScreenBank, ScreenMode};
use log::*;
use serde::Deserialize;
use serde::Serialize;

const THIRTY_TWO_KB: usize = 0x8000;

#[derive(Serialize, Deserialize, Copy, Clone)]
pub struct Axrom {
    bank_select: u8,
    mirror_select: u8,
    last_page_start: usize,
}

impl Axrom {
    pub fn new(last_page_start: usize) -> Axrom {
        Axrom {
            bank_select: 0,
            mirror_select: 0,
            last_page_start,
        }
    }
}

impl Mapper for Axrom {
    fn store_prg(&mut self, address: u16, val: u8, _rom: &mut Rom) {
        if address >= 0x8000 {
            self.bank_select = val & 0b111;
            self.mirror_select = (val >> 4) & 1;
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
        } else {
            rom.from_prg_rom(
                (self.bank_select as usize * THIRTY_TWO_KB)
                    + (address as usize - 0x8000),
            )
        }
    }

    fn ld_chr(&self, address: u16, rom: &Rom) -> u8 {
        rom.from_chr_ram(address as usize)
    }

    fn store_chr(&mut self, address: u16, val: u8, rom: &mut Rom) {
        rom.put_chr_ram(address as usize, val);
    }

    fn reset(&mut self) {
        self.bank_select = 0;
    }

    fn get_mirroring(&self, _rom: &Rom) -> ScreenMode {
        match self.mirror_select {
            0 => ScreenMode::OneScreenSwap(ScreenBank::Lower),
            1 => ScreenMode::OneScreenSwap(ScreenBank::Upper),
            _ => panic!("2 bit number can't be greater than 1"),
        }
    }
}
