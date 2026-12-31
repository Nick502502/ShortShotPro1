//! Lichtkader voor een gekozen afstand. Bij een lens zonder contacten tekent 3.82 twee kaders uit de brandpuntsafstand van MOUNT ADAPTOR SETTING: wit voor oneindig en blauw voor 2 m (0xfa2dbc, stand 3).
//! Plaats en maat van het kader verlopen recht evenredig met 1/afstand (0xf9542c), dus elk ander kader ligt op de lijn door die twee.
use crate::*;
use core::ptr::{addr_of, addr_of_mut};
// (1/d - 1/65,535) / (1/2 - 1/65,535) * 256
static DEEL: [i32; 7] = [0, 520, 344, 256, 168, 98, 0];
unsafe fn afstand() -> usize { let a = read_volatile(addr_of!((*STAND).afstand)) as usize; if a < 7 && kaal() { a } else { 0 } }
type Rechthoek = unsafe extern "C" fn(i32, i32, i32, i32, u32, u32, u32, u32, u32, u32);
const TEKEN: u32 = 0x143_2658;
/// in de plaats van bl 0x1432658 op 0x14620d8: het blauwe kader voor 2 m
#[no_mangle]
pub unsafe extern "C" fn dichtbij(x0: i32, y0: i32, x1: i32, y1: i32, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32) {
    if afstand() == 0 { return core::mem::transmute::<usize, Rechthoek>(TEKEN as usize)(x0, y0, x1, y1, a, b, c, d, e, f) }
    w!(dicht = [x0, y0, x1, y1]); w!(dicht_ok = 1);
}
/// in de plaats van bl 0x1432658 op 0x1462174: het witte kader
#[no_mangle]
pub unsafe extern "C" fn licht(x0: i32, y0: i32, x1: i32, y1: i32, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32) {
    let mut k = [x0, y0, x1, y1]; let n = afstand(); let mut s = [0, 0];
    if n != 0 && w!(dicht_ok) != 0 {
        let v = w!(dicht); let q = DEEL[n]; let mut i = 0;
        while i < 4 { k[i] += ((v[i] - k[i]) * q + 128) >> 8; i += 1; }
        s = [(k[0] + k[2] - x0 - x1) / 2, (k[1] + k[3] - y0 - y1) / 2];
        k = [k[0].max(0), k[1].max(0), k[2].min(638), k[3].min(478)];
    }
    w!(dicht_ok = 0); w!(schuif = s);
    core::mem::transmute::<usize, Rechthoek>(TEKEN as usize)(k[0], k[1], k[2], k[3], a, b, c, d, e, f)
}
/// zoveel schuift het scherpstelveld mee
pub unsafe fn schuif() -> [i32; 2] { if afstand() == 0 { [0, 0] } else { w!(schuif) } }
