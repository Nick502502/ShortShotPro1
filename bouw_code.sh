#!/bin/bash
# Rust-code van de vaste delen bouwen -> uit/code/ (ELF): recepten (crate/), verhoudingen (bv/), effecten (ef/).
# bouw_code.sh ver: enkel xp1rec-bewerk, met het blad op RECEPT_BASIS (onze/bewerken.py roept dit op zodra de lengte van STIJL.BIN bekend is)
set -euo pipefail; K=$(dirname "$(readlink -f "$0")"); mkdir -p "$K/uit/code"
export MAPNAAM=${MAPNAAM:-SHOTPRO}          # map op de kaart (gedeeld/pad.rs)
export RUSTFLAGS="--remap-path-prefix=$K=."
# bouw MAP DOELMAP PROGRAMMA NAAM [KENMERKEN]
bouw() { ( cd "$K/$1"; export CARGO_TARGET_DIR=$K/uit/$2; nice cargo build --release --target armv7r-none-eabi --offline ${5:+--features "$5"} 2>&1 | tail -40 | cut -c1-220
  cp "$CARGO_TARGET_DIR/armv7r-none-eabi/release/$3" "$K/uit/code/$4" ); }
uit() { local v=$1; [ "${!v:-1}" = 0 ]; }          # schakelaar op 0?
F=,fnknop; uit FN_RECEPTEN && F=                   # Fn opent de receptenlijst, enkel op de samengevoegde kaart (v42 blijft gelijk aan V4.2)
S=,snelsom; uit SNEL_SOM && S=                     # versnelling: controlegetallen
bewerk() { local C=,voorc; uit RECEPT_C && C=      # recepten in plaats van CUSTOM 1-7 in de menu's; klein gebouwd (z), want ffboot.bin mag hoogstens 65535 bytes zijn
  CARGO_PROFILE_RELEASE_OPT_LEVEL=z bouw crate doel xp1rec xp1rec-bewerk "samen,bewerk$F$C$S"; }
if [ "${1:-}" != ver ]; then
  bouw crate doel xp1rec xp1rec-samen "samen$F"    # met verhoudingen en effecten op dezelfde kaart
fi
uit RECEPT_BEWERK || bewerk                        # samen, en recepten bewerken op de camera (crate/src/blad.rs)
[ "${1:-}" != ver ] || exit 0
bouw bv doel-bv xp1bv xp1bv
E=foto; uit EFFECT_FOTO && E=; bouw ef doel-ef xp1ef xp1ef "$E"          # zie onze/foto.py
