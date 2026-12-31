//! RESET van het menu zet ook onze eigen instellingen terug (module reset15).
//! 3.82 roept haar RESET (0xf171b0) pas nadat OK gekozen is, op een enkele plaats (0xf18228). Wij komen daar tussen: wat vooraf moet, dan RESET van de camera zelf, dan de rest.
//! Wat teruggezet wordt staat in LIJST; module.py vult ze in uit lijst.json. Hier staat geen enkele instelling met naam.
#![no_std]
#![no_main]
use core::ptr::{read_volatile, write_volatile};
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }
macro_rules! camera { ($a:expr, fn($($t:ty),*) $(-> $r:ty)?) => { core::mem::transmute::<usize, unsafe extern "C" fn($($t),*) $(-> $r)?>($a as usize) } }

/// Een regel: soort, en twee getallen
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Regel { soort: u32, a: u32, b: u32 }
const VOOR: u32 = 1;          // functie a roepen, voor RESET van de camera
const NUMMER: u32 = 2;        // eigen instelnummer a: onze zetter krijgt de code voor de beginwaarde
const WOORD: u32 = 3;         // woord op adres a wordt b
const BYTE: u32 = 4;          // byte op adres a wordt b
const BLOK: u32 = 5;          // woord op plaats a van het instellingenblok 0x9caf04 wordt b, vlak voor de camera dat blok zelf voor de laatste keer bewaart
const NA: u32 = 6;            // functie a roepen, na RESET van de camera
const BLOKHALF: u32 = 7;      // hetzelfde met een half woord
const N: usize = 48;
const LEEG: Regel = Regel { soort: 0, a: 0, b: 0 };
#[no_mangle]
#[link_section = ".lijst"]
pub static LIJST: [Regel; N] = [LEEG; N];

unsafe fn elk(f: impl Fn(Regel)) { let p = core::ptr::addr_of!(LIJST) as *const Regel; for i in 0..N { let r = read_volatile(p.add(i)); if r.soort != 0 { f(r) } } }

/// In de plaats van de oproep van 0xf171b0 op 0xf18228: de gebruiker koos OK
#[no_mangle]
pub unsafe extern "C" fn reset_alles() {
    elk(|r| if r.soort == VOOR { camera!(r.a, fn())() });
    camera!(0xf171b0, fn())();
    elk(|r| match r.soort {
        NUMMER => camera!(0x793814, fn(u32, u32, u32, u32))(r.a, 0x1aff_ffff, 0, 7),          // rechtstreeks: 0x79ac60 zou er telkens het hele blok bij bewaren
        WOORD => write_volatile(r.a as *mut u32, r.b),
        BYTE => write_volatile(r.a as *mut u8, r.b as u8),
        NA => camera!(r.a, fn())(),
        _ => {}
    });
}
/// In de plaats van de laatste oproep van 0x7935ec in RESET (0xf17fc4): zo komt er geen enkele keer bewaren bij
#[no_mangle]
pub unsafe extern "C" fn reset_blok(blok: u32) -> u32 {
    elk(|r| match r.soort { BLOK => write_volatile((0x9c_af04 + r.a) as *mut u32, r.b), BLOKHALF => write_volatile((0x9c_af04 + r.a) as *mut u16, r.b as u16), _ => {} });
    camera!(0x7935ec, fn(u32) -> u32)(blok)
}
/// In de plaats van 0xef5eec (de camera haar instellingen laten doorgeven aan de opname) voor onze extra films en voor de WB-shift van een recept.
/// Na RESET sluit de camera het opnamescherm en opent het opnieuw; tussenin staat de toestand van dat scherm (0x11f2c48) op 0. Onze filmcode vroeg er precies dan om, en dan ging het scherm
/// nooit meer open: zwart beeld, geen enkele knop werkt (wild-13 en wild-14). Nu slaan we die beurt over; de vragers proberen het zelf later opnieuw (na 2 s, en na 1 s).
#[no_mangle]
pub unsafe extern "C" fn vraag() -> i32 {
    if read_volatile(0x11f_2c48 as *const u16) == 0 { return 0 }
    camera!(0xef5eec, fn() -> i32)()
}
