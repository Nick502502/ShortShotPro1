//! Manueel scherpstellen in de optische zoeker (module ovf14, . Elke ingang komt in de plaats van een sprong van de firmware (zie ../../module.py).
//! Alles loopt op kern 0. Geen enkel hardwareblok wordt aangeraakt: enkel lezen, tekenen met de rechthoek van de firmware en de eigen toetsen van de camera.
#![no_std]
#![no_main]
use core::ptr::{read_volatile, write_volatile};
mod afstel;
mod helder;
mod hulp;
mod kader;
mod loep;
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }
pub unsafe fn r32(a: u32) -> u32 { read_volatile(a as *const u32) }
macro_rules! camera { ($a:expr, fn($($t:ty),*) $(-> $r:ty)?) => { core::mem::transmute::<usize, unsafe extern "C" fn($($t),*) $(-> $r)?>($a as usize) } }
pub(crate) use camera;

/// instelling (nummer = afstand vanaf 0x9cb2fc)
pub unsafe fn inst(n: u32) -> u32 { r32(0x9c_b2fc + n) }
/// 0 = geen loep, 3 = loep open. Een byte: 3.82 laat de drie bytes erachter gevuld na het verplaatsen van het scherpstelveld
pub unsafe fn loep_stand() -> u32 { inst(0x3ec) & 0xff }
pub unsafe fn optisch() -> bool { inst(0x1b0) == 2 }
/// lens zonder contacten: geen lens die antwoordt (0xa42fdc) en alle contacten open (0x9cf838)
pub unsafe fn kaal() -> bool { r32(0xa4_2fdc) != 1 && r32(0x9c_f838) == 0 }
pub unsafe fn half() -> bool { r32(0xfff8_9014) & 4 == 0 }
pub unsafe fn opname() -> bool { r32(0x9c_f4b0) == 3 && r32(0x9d_16b8) == 0 }
/// opnamescherm in rust, optische zoeker, scherpstelling M, ontspanknop los
pub unsafe fn rust() -> bool { !half() && opname() && inst(0xf4) == 0 && optisch() }
/// tikken van 10 ms
pub unsafe fn klok() -> u32 { r32(0x400c_2818) }

/// vaste plaats 0x8ebc00: vooraan de instellingen (die schrijft het instelmenu), daarachter wat wij zelf onthouden
#[repr(C)]
pub struct Stand {
    pub merk: u32,          // 'OVIF'
    pub afstand: u8,        // 0 Auto, 1 1 m, 2 1,5 m, 3 2 m, 4 3 m, 5 5 m, 6 oneindig
    pub hulp: u8,           // 0 uit, 1 aan
    pub hulp_evf: u8,       // 0 niet op lcd en EVF, 1 overal, 2 enkel lcd en EVF
    _over: [u8; 5],
    pub vorige: u32,        // wat er op 0x85a8b0 stond (module.py vult het in)
    _over2: [u8; 12],
}
#[repr(C)]
pub struct Werk {
    // loep
    pub fase: u32, pub neer: u32, pub sinds: u32, pub t0: u32, pub vlag: u32, pub door: u32,
    // hulp
    pub n: u32, pub vorig: [u32; 2], pub glad: i32, pub hoog: i32, pub laag: i32, pub voorbij: u32, pub groen: u32, pub onder: u32, pub vol: u32, pub getoond: i32, pub wacht: u32, pub bekend: u32, pub stil: u32, pub waar: u32, pub ruis: i32, pub dicht_n: u32, pub tel: u32, pub anders: u32, pub licht: u32, pub ref_t: u32, pub ref_m: [u32; 16], pub tijd: u32,
    // kader
    pub dicht: [i32; 4], pub dicht_ok: u32, pub schuif: [i32; 2],
    pub proef: u32,
}
pub const STAND: *mut Stand = 0x8e_bc00 as *mut Stand;
pub const WERK: *mut Werk = 0x8e_ba00 as *mut Werk;
macro_rules! w { ($v:ident) => { read_volatile(addr_of!((*crate::WERK).$v)) }; ($v:ident = $e:expr) => { { let e = $e; write_volatile(addr_of_mut!((*crate::WERK).$v), e) } } }
pub(crate) use w;
