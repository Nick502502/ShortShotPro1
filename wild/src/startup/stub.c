/* 5.0.wild van de SD-kaart: lezen, uitpakken, nakijken, overdragen. Eigen code. Schrijft nooit in het interne geheugen: er staat hier geen enkele NAND-opdracht in.
   1. SHOTPRO/WILD.BIN lezen met de bestandsfuncties van de boot-ROM (dezelfde die ffboot.bin net gelezen hebben)
   2. som nakijken; fout of weg = gewone 3.82
   3. gewone lader van 3.82 (met haak.c in haar lege stuk) uitpakken op 0, de delen van WILD.BIN op hun plaats
   4. overdragen aan de lader, die alles verder zelf uit het interne geheugen leest */
typedef unsigned int u32; typedef unsigned short u16; typedef unsigned char u8;
#define REG(a) (*(volatile u32 *)(a))
#define HOOG(a) ((u32)(a) | 0x40000000u)          /* zelfde geheugen, buiten de cache om */
struct inst { u32 maat, pak, pak_n, uit_n, som, wild_n, wild_som, stand, merk; };
extern struct inst inst;
extern void vang(void);
volatile u32 gevangen;
#define PAKJE 0x04000000u                          /* WILD.BIN komt hier (vrij tot de app loopt) */
#define KLAAR 0x5344574bu

/* ---- lampjes: poort 15, pin 2 = groen, pin 0 = oranje, laag = aan (gezien op een camera door rjcalow) ---- */
#define LAMP 0xfff893c0u
static void lampen(void) { REG(LAMP + 0x18) &= ~0x33u; REG(LAMP + 0x0c) = 0x00330000u; REG(LAMP + 0x08) = 0x00050005u; REG(LAMP) = 0x00050001u; REG(LAMP + 4) = 0x00050005u; }
static void lamp(int groen, int oranje) { REG(LAMP) = 0x00050000u | (groen ? 0 : 4u) | (oranje ? 0 : 1u); }

/* som van woorden: a = optelsom, b = som van de tussenstanden; bouw.py en haak.c rekenen hetzelfde */
static u32 som(u32 p, u32 n) { u32 a = 1, b = 0; const volatile u32 *w = (const volatile u32 *)p; for (n >>= 2; n; n--) { a += *w++; b += a; } return b ^ (a << 16 | a >> 16); }

/* ---- boot-ROM (Petit FatFs): open geeft 0 als het lukt; read hoogstens 65535 bytes ---- */
static int lees_kaart(void) {
    int (*open)(const char *) = (int (*)(const char *))0x80001a74u;
    int (*read)(u8 *, u32, u16 *) = (int (*)(u8 *, u32, u16 *))0x80001b38u;
    u32 fs = REG(0xfff00000u), n = inst.wild_n;
    if (!fs || REG(0x80001a78u) != 0xe92d4030u || REG(0x80001b38u) != 0xe92d5ff0u) return 1;          /* andere boot-ROM dan we kennen: niet aanroepen */
    if (open("SHOTPRO/WILD.BIN")) return 2;
    if (REG(fs + 0x20) != n) return 3;
    for (u32 at = 0; at < n; at += 0x8000) {
        u32 k = n - at > 0x8000 ? 0x8000 : n - at; volatile u16 echt = 0;
        lamp(!(at >> 17 & 1), 0);
        if (read((u8 *)HOOG(PAKJE + at), k, (u16 *)&echt) || echt != k) return 4;
    }
    return 0;
}

/* ---- uitpakken (deflate zonder kop) ---- */
struct tab { u16 snel[1024], tel[16], volg[288]; };          /* snel: code tot 10 bits -> teken | lengte << 9; langere codes bit voor bit */
static struct tab tl, td;
static const u8 *in; static u32 in_n, buf, cnt; static int kapot;
static inline void vul(void) { while (cnt <= 24) { if (in_n) { buf |= (u32)*in++ << cnt; in_n--; } else if (cnt == 0) { kapot = 1; cnt += 8; } else return; cnt += 8; } }
static u32 bits(u32 n) { vul(); u32 v = buf & ((1u << n) - 1); buf >>= n; if (cnt < n) { kapot = 1; cnt = 0; } else cnt -= n; return v; }
static int tabel(struct tab *t, const u8 *len, u32 n) {
    u32 code = 0, volg[16], plek[16]; for (int i = 0; i < 16; i++) t->tel[i] = 0;
    for (u32 i = 0; i < n; i++) t->tel[len[i]]++;
    t->tel[0] = 0; plek[0] = 0; for (int i = 1; i < 16; i++) { code = (code + t->tel[i - 1]) << 1; volg[i] = code; plek[i] = plek[i - 1] + t->tel[i - 1]; if (code + t->tel[i] > 1u << i) return 1; }
    for (u32 i = 0; i < 512; i++) ((volatile u32 *)t->snel)[i] = 0;
    for (u32 s = 0; s < n; s++) {
        u32 l = len[s]; if (!l) continue;
        u32 c = volg[l]++, r = 0; t->volg[plek[l]++] = (u16)s; if (l > 10) continue;
        for (u32 k = 0; k < l; k++) r |= (c >> k & 1) << (l - 1 - k);
        for (; r < 1024; r += 1u << l) t->snel[r] = (u16)(s | l << 9);
    }
    return 0;
}
static u32 teken(const struct tab *t) {
    vul(); u32 v = t->snel[buf & 1023], l = v >> 9;
    if (l) { if (l > cnt) { kapot = 1; return 256; } buf >>= l; cnt -= l; return v & 511; }
    u32 code = 0, eerst = 0, i = 0; v = buf;
    for (l = 1; l < 16 && l <= cnt; l++) { code |= v & 1; v >>= 1; u32 n = t->tel[l]; if (code < eerst + n) { buf >>= l; cnt -= l; return t->volg[i + code - eerst]; } i += n; eerst = (eerst + n) << 1; code <<= 1; }
    kapot = 1; return 256;
}
static const u16 lb[29] = {3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258}, db[30] = {1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577};
static const u8 le[29] = {0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0}, de[30] = {0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13}, vo[19] = {16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15};
static int pakuit(u32 van, u32 n, u32 naar, u32 max) {
    static u8 len[320]; u8 *b = (u8 *)naar, *p = b, *e = b + max; u32 laatste;
    in = (const u8 *)van; in_n = n; buf = cnt = 0; kapot = 0;
    do {
        laatste = bits(1); u32 soort = bits(2);
        if (soort == 0) { u32 w = cnt & 7; buf >>= w; cnt -= w; u32 k = bits(16), q = bits(16); if ((k ^ q) != 0xffff || k > (u32)(e - p)) return 1; while (k--) *p++ = (u8)bits(8); if (kapot) return 1; continue; }
        if (soort == 3) return 1;
        if (soort == 1) { u32 i = 0; for (; i < 144; i++) len[i] = 8; for (; i < 256; i++) len[i] = 9; for (; i < 280; i++) len[i] = 7; for (; i < 288; i++) len[i] = 8; tabel(&tl, len, 288); for (i = 0; i < 30; i++) len[i] = 5; tabel(&td, len, 30); }
        else {
            u32 a = bits(5) + 257, d = bits(5) + 1, c = bits(4) + 4, i; if (a > 286 || d > 30) return 1;
            for (i = 0; i < 19; i++) len[i] = 0; for (i = 0; i < c; i++) len[vo[i]] = (u8)bits(3); if (tabel(&tl, len, 19)) return 1;
            for (i = 0; i < a + d;) { u32 s = teken(&tl), v = 0, k = 1; if (kapot) return 1; if (s < 16) v = s; else if (s == 16) { if (!i) return 1; v = len[i - 1]; k = 3 + bits(2); } else if (s == 17) k = 3 + bits(3); else k = 11 + bits(7); if (i + k > a + d) return 1; while (k--) len[i++] = (u8)v; }
            if (tabel(&td, len + a, d) || tabel(&tl, len, a)) return 1;
        }
        for (;;) {
            u32 s = teken(&tl); if (kapot) return 1;
            if (s < 256) { if (p == e) return 1; *p++ = (u8)s; continue; }
            if (s == 256) break;
            if ((s -= 257) > 28) return 1;
            u32 k = lb[s] + bits(le[s]); s = teken(&td); if (kapot || s > 29) return 1;
            u32 d = db[s] + bits(de[s]); if (kapot || d > (u32)(p - b) || k > (u32)(e - p)) return 1;
            const u8 *q = p - d; while (k--) *p++ = *q++;
        }
    } while (!laatste);
    return p != e;
}

/* ---- cache: enkel terwijl we uitpakken, en altijd doorschrijvend (er kan dus nooit iets in de cache achterblijven) ---- */
static void cache(int aan) {
    u32 s, n; __asm__ volatile("mrc p15, 0, %0, c0, c0, 4" : "=r"(n)); if ((n >> 8 & 0xff) < 8) return;          /* geen gebied 7: zonder cache, enkel trager */
    __asm__ volatile("dsb\n mrc p15, 0, %0, c1, c0, 0" : "=r"(s)); s &= ~0x1004u;
    __asm__ volatile("mcr p15, 0, %0, c1, c0, 0\n isb" :: "r"(s) : "memory");
    __asm__ volatile("mcr p15, 0, %0, c6, c2, 0\n isb\n mcr p15, 0, %1, c6, c1, 2\n mcr p15, 0, %1, c6, c1, 0\n mcr p15, 0, %2, c6, c1, 4\n mcr p15, 0, %3, c6, c1, 2\n dsb\n isb"
        :: "r"(7), "r"(0), "r"(0x302), "r"(aan ? 27u << 1 | 1 : 0) : "memory");
    __asm__ volatile("mcr p15, 0, %0, c15, c5, 0\n mcr p15, 0, %0, c7, c5, 0\n dsb\n isb" :: "r"(0) : "memory");
    if (aan) __asm__ volatile("mcr p15, 0, %0, c1, c0, 0\n isb" :: "r"(s | 0x1004u) : "memory");
}
static void overdragen(void) {
    u32 s, c; __asm__ volatile("dsb\n mrc p15, 0, %0, c1, c0, 0" : "=r"(s)); s &= ~0x3005u;          /* bewaking, caches en hoge vectoren uit, zoals na een gewone start */
    __asm__ volatile("mcr p15, 0, %0, c1, c0, 0\n isb\n mcr p15, 0, %1, c7, c5, 0\n dsb\n isb" :: "r"(s), "r"(0) : "memory");
    __asm__ volatile("mrs %0, cpsr" : "=r"(c));
    __asm__ volatile("cps #0x17\n mov sp, %0\n msr cpsr_c, %1" :: "r"(0x01f50000u), "r"(c) : "memory");
    volatile u32 *v = (volatile u32 *)0x30; u32 oud = *v; *v = (u32)vang;
    __asm__ volatile("dsb\n isb\n cpsie a" ::: "memory");
    for (volatile u32 i = 0; i < 0x1000; i++) { }
    __asm__ volatile("cpsid a\n dsb\n isb" ::: "memory");
    *v = oud; __asm__ volatile("dsb\n mov r0, #0\n mcr p15, 0, r0, c7, c5, 0\n dsb\n isb\n bx r0" ::: "r0", "memory");
    __builtin_unreachable();
}

void start(void) {
    int fout = 9; lampen();
    if (inst.merk != 0x53575058u) for (;;) __asm__ volatile("wfi");
    for (int i = 0; i < 3 && fout; i++) { fout = lees_kaart(); if (!fout && som(HOOG(PAKJE), inst.wild_n) != inst.wild_som) fout = 5; }
    u32 pak = (u32)&inst - 0x80 + inst.pak; lamp(1, 0);
    cache(1);
    int l = pakuit(pak, inst.pak_n, 0, inst.uit_n);
    if (!fout) { const u32 *d = (const u32 *)PAKJE; for (u32 i = 0; i < d[1]; i++) if (pakuit(PAKJE + d[4 + 4 * i], d[5 + 4 * i], d[6 + 4 * i], d[7 + 4 * i])) fout = 6; }
    cache(0);
    if (l || som(HOOG(0), inst.uit_n) != inst.som) if (pakuit(pak, inst.pak_n, HOOG(0), inst.uit_n) || som(HOOG(0), inst.uit_n) != inst.som) for (;;) __asm__ volatile("wfi");          /* lader zelf stuk: niets starten */
    REG(HOOG(inst.stand)) = fout ? fout : KLAAR;
    lamp(0, fout);
    if (fout) for (volatile u32 i = 0; i < 1500000u; i++) { }          /* oranje, een tel of twee */
    overdragen();
}
