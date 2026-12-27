/* Eigen code op een vaste plaats in het vulgebied 0xff van de gewone lader. De kaart zet de hele lader in het RAM, dus deze code staat er vanaf het begin
   en hoeft nergens heen gekopieerd te worden. */
ENTRY(STAND)
PHDRS { mod PT_LOAD FLAGS(7); }
SECTIONS
{
  INCLUDE mod.ld
}
