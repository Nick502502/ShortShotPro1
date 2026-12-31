//! PLAY van 5.0.wild in eigen code (module play): gegevens bij de foto, infoscherm, histogram, vragen (wissen, beveiligen, draaien, uitsnijden, verkleinen).
//! De functies krijgen dezelfde naamplaats als die van Fujifilm; module.py zet elke verwijzing om en wist de oude.
#![no_std]
#![no_main]
#![allow(static_mut_refs)]
mod camera; mod info; mod foto; mod vraag; mod pagina; mod snel; mod rest;
#[panic_handler] fn paniek(_: &core::panic::PanicInfo) -> ! { loop {} }

/// Korte tekst op de stapel, altijd met een nul erachter.
pub struct Rij { b: [u8; 32], n: usize }
impl Rij {
    pub fn new() -> Rij { Rij { b: [0; 32], n: 0 } }
    pub fn c(&mut self, c: u8) -> &mut Rij { if self.n < 31 { self.b[self.n] = c; self.n += 1; } self }
    pub fn s(&mut self, s: &[u8]) -> &mut Rij { for &c in s { self.c(c); } self }
    /// geheel getal, links uitgelijnd
    pub fn g(&mut self, v: i32) -> &mut Rij {
        let mut v = v; if v < 0 { self.c(b'-'); v = -v; }
        let (mut t, mut i) = ([0u8; 10], 0); loop { t[i] = b'0' + (v % 10) as u8; v /= 10; i += 1; if v == 0 { break; } }
        while i > 0 { i -= 1; self.c(t[i]); } self
    }
    /// uit het geheugen, hoogstens n tekens, stopt bij een nul
    pub unsafe fn m(&mut self, a: u32, n: u32) -> &mut Rij { for i in 0..n { let c = camera::r8(a + i); if c == 0 { break; } self.c(c); } self }
    pub fn kort(&mut self, n: usize) -> &mut Rij { while self.n > n { self.n -= 1; self.b[self.n] = 0; } self }
    pub fn len(&self) -> u32 { self.n as u32 }
    pub fn p(&self) -> *const u8 { self.b.as_ptr() }
    pub unsafe fn op(&self, x: u32, y: u32) { camera::tekst(x, y, self.p()) }
}
/// aantal cijfers; -1 voor een negatief getal (zoals Fujifilm)
pub fn cijfers(v: i32) -> i32 { if v < 0 { return -1; } let (mut v, mut n) = (v, 0); loop { v /= 10; n += 1; if v == 0 { return n; } } }
pub const I: u32 = 0xff00_0000;          // pictogram
