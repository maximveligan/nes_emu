use super::rom::{Rom, ScreenMode};
use anyhow::anyhow;
use axrom::*;
use cnrom::*;
use enum_dispatch::enum_dispatch;
use nrom::*;
use serde::Deserialize;
use serde::Serialize;
use sxrom::*;
use txrom::*;
use unrom::*;

pub mod axrom;
pub mod cnrom;
pub mod nrom;
pub mod sxrom;
pub mod txrom;
pub mod unrom;

#[enum_dispatch]
pub trait Mapper {
    fn ld_prg(&self, addr: u16, rom: &Rom) -> u8;
    fn ld_chr(&self, addr: u16, rom: &Rom) -> u8;
    fn store_prg(&mut self, addr: u16, val: u8, rom: &mut Rom);
    fn store_chr(&mut self, addr: u16, val: u8, rom: &mut Rom);
    fn get_mirroring(&self, rom: &Rom) -> ScreenMode {
        rom.header.screen.clone()
    }
    fn reset(&mut self) {}
}

#[enum_dispatch(Mapper)]
#[derive(Clone, Serialize, Deserialize)]
pub enum MapperKind {
    Nrom(Nrom),
    Sxrom(Sxrom),
    Unrom(Unrom),
    Axrom(Axrom),
    Txrom(Txrom),
    Cnrom(Cnrom),
}

impl MapperKind {
    pub fn try_from_rom(rom: &mut Rom) -> Result<Self, anyhow::Error> {
        match rom.header.mapper {
            0 => {
                let use_chr_ram = !rom.chr_ram_empty();
                Ok(MapperKind::Nrom(Nrom::new(rom.prg_rom_len(), use_chr_ram)))
            }
            1 => {
                rom.fill_prg_ram();
                let use_chr_ram = !rom.chr_ram_empty();
                let last_page_start = rom.prg_rom_len() - 0x4000;
                Ok(MapperKind::Sxrom(Sxrom::new(use_chr_ram, last_page_start)))
            }
            2 => {
                let last_page_start = rom.prg_rom_len() - 0x4000;
                Ok(MapperKind::Unrom(Unrom::new(last_page_start)))
            }
            3 => {
                let use_chr_ram = !rom.chr_ram_empty();
                Ok(MapperKind::Cnrom(Cnrom::new(
                    rom.prg_rom_len(),
                    use_chr_ram,
                )))
            }
            4 => {
                let last_page_start = rom.prg_rom_len() - 0x4000;
                let use_chr_ram = !rom.chr_ram_empty();
                Ok(MapperKind::Txrom(Txrom::new(use_chr_ram, last_page_start)))
            }
            7 => {
                let last_page_start = rom.prg_rom_len() - 0x8000;
                Ok(MapperKind::Axrom(Axrom::new(last_page_start)))
            }
            n => Err(anyhow!("Unsupported mapper: {}", n)),
        }
    }
}
