//! Opnamescherm van 5.0.wild: eigen tekenfuncties. Elke functie met `ingang` komt in de plaats van een functie van Fujifilm (zie ../module.py).
#![no_std]
#![no_main]
#[macro_use]
mod basis;
mod onderdeel;
mod onderbalk;
mod schaal;
mod boven;
mod klein;
mod lijnen;
mod scherm;
mod keus;
mod indeling;
#[macro_use]
mod menu;
mod menu15;
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }
