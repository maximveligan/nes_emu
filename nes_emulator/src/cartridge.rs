use crate::cartridge::{
    mapper::{Mapper, MapperKind},
    rom::{Rom, ScreenMode},
};

pub mod mapper;
pub mod rom;

pub struct Cartridge {
    pub mapper: MapperKind,
    pub rom: Rom,
}

impl Cartridge {
    pub fn new(mut rom: Rom) -> Result<Self, anyhow::Error> {
        Ok(Self {
            mapper: MapperKind::try_from_rom(&mut rom)?,
            rom,
        })
    }

    pub fn ld_prg(&self, addr: u16) -> u8 {
        self.mapper.ld_prg(addr, &self.rom)
    }

    pub fn ld_chr(&self, addr: u16) -> u8 {
        self.mapper.ld_chr(addr, &self.rom)
    }

    pub fn store_prg(&mut self, addr: u16, val: u8) {
        self.mapper.store_prg(addr, val, &mut self.rom);
    }

    pub fn store_chr(&mut self, addr: u16, val: u8) {
        self.mapper.store_chr(addr, val, &mut self.rom);
    }

    pub fn get_mirroring(&self) -> ScreenMode {
        self.mapper.get_mirroring(&self.rom)
    }

    // pub fn set_mirroring(&mut self) -> ScreenMode {
    //     self.rom = get_mirroring(&self.rom)
    // }

    pub fn reset(&mut self) {
        self.mapper.reset();
    }

    pub fn clone_chr_ram(&self) -> Vec<u8> {
        self.rom.clone_chr_ram()
    }
}
