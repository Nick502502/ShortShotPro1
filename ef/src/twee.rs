// ---------------------------------------------------------------------------------------------------------------------------------------
// REC3-B, enkel voor het blok foto/ (kenmerk twee): hetzelfde beeld in twee stukken, elk op een eigen kern. Rijen 0..s en s..h; s = veelvoud van 16.
// Samen precies hetzelfde beeld als `beeld` (proef efpc, b1/pc2).
pub const RAND: usize = R + 2;                                        // celrijen voorbij de grens die het bovenste stuk nodig heeft
#[repr(C, align(64))]
pub struct Staart { pub ring: [[u16; RB]; RAND], pub leeg: [u8; RAND] }
type Kopie = unsafe fn(*mut u32, *const u32, usize);
unsafe fn maskerrij(e: &mut Werk, beeld: *mut u32, stap: usize, m: usize, kopie: Kopie) {
    if m % 2 == 0 {
        #[cfg(feature = "snelkorrel")] masker_snel(beeld.add(m * stap), e.acc.as_mut_ptr(), e.w as usize / 2);
        #[cfg(not(feature = "snelkorrel"))] {
        let n = e.w as usize / 2; let mut buf = [0u32; STUK]; let rij = beeld.add(m * stap) as *const u32; let mut q = 0;
        while q < n { let l = if n - q < STUK { n - q } else { STUK }; kopie(buf.as_mut_ptr(), rij.add(q), l); e.masker(&buf, q, l); q += l; } }
    }
    e.masker_eind(m);
}
/// Bovenste stuk, VOOR het onderste begint te schrijven: licht net onder de grens onthouden.
/// # Safety
/// zie `beeld`
#[inline(never)]
pub unsafe fn staart(e: &mut Werk, t: &mut Staart, beeld: *mut u32, stap: usize, s: usize, kopie: Kopie) {
    if e.halation == 0 { return; }
    let mut m = s; while m < s + RAND * D && m < e.h as usize { maskerrij(e, beeld, stap, m, kopie); m += 1; }
    let mut j = 0;
    while j < RAND { let n = (s / D + j) % RING; t.leeg[j] = e.leeg[n]; let mut i = 0; while i < RB { t.ring[j][i] = e.ring[n][i]; i += 1; } j += 1; }
    j = 0; while j < RING { e.leeg[j] = 1; j += 1; }
}
/// Onderste stuk, VOOR het bovenste de laatste 88 rijen boven de grens wijzigt: licht rond de grens onthouden. Geeft de eerste nog niet gelezen rij.
/// # Safety
/// zie `beeld`
#[inline(never)]
pub unsafe fn aanloop(e: &mut Werk, beeld: *mut u32, stap: usize, s: usize, kopie: Kopie) -> usize {
    e.ruis_tot = s as i32 - 2;
    if e.halation == 0 { return 0; }
    let mut m = s - (R + 1) * D; let tot = s + (R + 1) * D; let tot = if tot < e.h as usize { tot } else { e.h as usize };
    while m < tot { maskerrij(e, beeld, stap, m, kopie); m += 1; }
    e.v_rij = s as i32 / D as i32 - 2; e.halo_rij(s); m
}
/// Rijen y0..y1; m = eerste rij waarvan het licht nog niet gelezen is; t = licht voorbij y1 (bovenste stuk). `stop(y)` wordt elke 8 rijen gevraagd,
/// voor rij y begint. Geeft de eerste niet afgewerkte rij en m: daarmee kan een volgende aanroep precies verder gaan.
/// # Safety
/// zie `beeld`
#[inline(never)]
pub unsafe fn stuk(e: &mut Werk, t: Option<&Staart>, beeld: *mut u32, stap: usize, y0: usize, y1: usize, mut m: usize, kopie: Kopie, stop: &mut dyn FnMut(usize) -> bool) -> (usize, usize) {
    let (h, n) = (e.h as usize, e.w as usize / 2); let mut buf = [0u32; STUK]; let mut y = y0;
    while y < y1 {
        if y % 8 == 0 && stop(y) { return (y, m); }
        if e.halation != 0 {
            while m < h && m < y + VOORUIT {
                match t {
                    Some(t) if m >= y1 => if m % D == D - 1 { let (j, r) = (m / D - y1 / D, m / D % RING); e.leeg[r] = t.leeg[j]; let mut i = 0; while i < RB { e.ring[r][i] = t.ring[j][i]; i += 1; } },
                    _ => maskerrij(e, beeld, stap, m, kopie),
                }
                m += 1;
            }
        }
        let halo = e.halo_rij(y); let korrel = e.korrel != 0; if korrel { e.korrel_rij(y); }
        if halo || korrel {
            let rij = beeld.add(y * stap); let mut q = 0;
            while q < n {
                let l = if n - q < STUK { n - q } else { STUK };
                if korrel || e.licht(q, l) {
                    kopie(buf.as_mut_ptr(), rij.add(q), l);
                    if halo { e.halo_stuk(&mut buf, q, l); }
                    if korrel { e.korrel_stuk(y, &mut buf, q, l); }
                    kopie(rij.add(q), buf.as_ptr(), l);
                }
                q += l;
            }
        }
        y += 1;
    }
    (y1, m)
}
