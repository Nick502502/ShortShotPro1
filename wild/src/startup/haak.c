/* 5.0.wild van de SD-kaart: het deel dat blijft. Staat in het lege stuk 0x9000 van de gewone lader en in geen enkele sectie van wild.
   De camera leest haar eigen 3.82 uit het interne geheugen; telkens als een sectie binnen is, zetten we er de woorden van wild over.
   Sectie 2 staat al op haar plaats (stub.c) en wordt niet meer gelezen. Er is geen enkele NAND-opdracht: ook geen lees-opdracht van ons. */
typedef unsigned int u32; typedef unsigned short u16;
#define W(a) (*(volatile u32 *)(a))
#define HOOG(a) ((u32)(a) | 0x40000000u)
#define KLAAR 0x5344574bu
struct woord { u32 adres, oud, nieuw; };
struct haak {
    volatile u32 stand;              /* 00 door de stub: KLAAR of een foutnummer; daarna 0x10 = wild loopt, 0x20 = gewone 3.82 met de melding, 0x3x = gewone 3.82 */
    u32 s2, s2_n, s2_som;            /* 04 */
    u32 bak, bak_n, bak_som;         /* 10 lijsten met woorden van wild */
    u32 s4_som;                      /* 1c som van de gewone sectie 4 van 3.82 */
    u32 l4, l3, l5, l6;              /* 20 begin van elke lijst (0 = geen) */
    u32 lbank, lmeld;                /* 30 taalbank: wild, en de melding bij gewone 3.82; staan achter deze code */
    u32 haken, haken_n;              /* 38 */
    u32 stijl, stijl_n, stijl_som;   /* 40 FORMAT: maat en som van WILD.BIN */
    volatile u32 gelezen5, gelezen6; /* 4c meetwaarden voor de proeven */
};
extern struct haak H;

static u32 som(u32 p, u32 n) { u32 a = 1, b = 0; const u32 *w = (const u32 *)p; for (n >>= 5; n; n--) { for (int i = 0; i < 8; i++) { a += *w++; b += a; } } return b ^ (a << 16 | a >> 16); }
static void schoon(u32 a, u32 e) { for (a &= ~31u; a < e; a += 32) __asm__ volatile("mcr p15, 0, %0, c7, c10, 1" :: "r"(a)); }
static void vers(void) { __asm__ volatile("dsb\n mcr p15, 0, %0, c7, c5, 0\n mcr p15, 0, %0, c7, c5, 6\n dsb\n isb" :: "r"(0) : "memory"); }

/* lijst: {adres, woorden | vul << 31, gegevens}, op volgorde, sluit met adres 0. Geeft het eerste stuk dat voorbij 'tot' komt */
static u32 *zet(u32 *l, u32 tot, u32 weg) {
    while (l[0]) {
        u32 a = l[0], n = l[1] & 0x7fffffff, vul = l[1] >> 31; volatile u32 *d = (volatile u32 *)(a | weg); const u32 *s = l + 2;
        if (a + 4 * n > tot) break;
        l += vul ? 3 : 2 + n;
        if (vul) { u32 v = *s; for (u32 i = 0; i < n; i++) *d++ = v; } else for (u32 i = 0; i < n; i++) *d++ = *s++;
        if (!weg) schoon(a, a + 4 * n);
    }
    __asm__ volatile("dsb" ::: "memory");
    return l;
}
static void alles(u32 l) { if (l) { zet((u32 *)l, ~0u, 0); vers(); } }
static void woord(u32 a, u32 v) { W(a) = v; schoon(a, a + 4); }

void lader(void) {
    u32 st = H.stand, s4 = 0;
    W(0x400a0000) |= 0xc00; W(0x400a0008) |= 0x800;          /* toetsen Fn en wiel niet ingedrukt, en 'aangezet met de schakelaar': anders zet 3.82 zichzelf uit (gezien door rjcalow op een camera) */
    if (st == KLAAR && som(H.s2, H.s2_n) != H.s2_som) st = 7;
    if (st == KLAAR && som(H.bak, H.bak_n) != H.bak_som) st = 8;
    for (int i = 0; i < 40 && !s4; i++) s4 = som(HOOG(0x774000), 0x2549c0) == H.s4_som;          /* het uitpakken kan nog lopen; en is dit wel 3.82? */
    if (!s4) { H.stand = 0x30; return; }
    const struct woord *w = (const struct woord *)H.haken; int wild = st == KLAAR;
    for (u32 i = 0; i < H.haken_n; i++) if (W(w[i].adres) != w[i].oud) { H.stand = 0x31; return; }
    if (wild) alles(H.l4);
    for (u32 i = 0; i < H.haken_n; i++) if (wild || i == 0) woord(w[i].adres, w[i].nieuw);          /* rij 0 = taalbank: ook voor de melding */
    if (wild) { woord(H.stijl, H.stijl_n); woord(H.stijl + 4, H.stijl_som); }
    H.stand = wild ? 0x10 : 0x20; schoon((u32)&H, (u32)&H + sizeof H); vers();
}
void na_s3(void) { alles(H.l3); }
void na_s5(void) { alles(H.l5); H.gelezen5++; }
void na_bank(u32 fout, u32 blok) { if (!fout && blok == 0x1060000 >> 17) { u32 l = H.stand == 0x10 ? H.lbank : H.lmeld; if (l) zet((u32 *)l, ~0u, 0); } }
/* sectie 6 komt stuk voor stuk binnen en is tot dan afgeschermd: schrijven buiten de cache en de afscherming om, en pas daarna meldt 3.82 het stuk als binnen */
void na_s6(u32 bytes) { H.gelezen6 = bytes; if (H.l6) { u32 *n = zet((u32 *)H.l6, 0x1420000 + bytes, 0x40000000); if ((u32)n != H.l6) { H.l6 = (u32)n; vers(); } } }
