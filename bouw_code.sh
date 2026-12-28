#!/bin/bash
# Rust-code van de vaste delen bouwen -> uit/code/ (ELF): recepten (crate/), verhoudingen (bv/), effecten (ef/).
# bouw_code.sh ver: enkel xp1rec-bewerk, met het blad op RECEPT_BASIS (onze/bewerken.py roept dit op zodra de lengte van STIJL.BIN bekend is)
set -euo pipefail; K=$(dirname "$(readlink -f "$0")"); mkdir -p "$K/uit/code"
S=$(python3 -I "$K/onze/schakelaars.py"); eval "$S"; export MAPNAAM          # onze/schakelaars.py: kenmerken per deel (K_..), INFO_GAP en de map op de kaart (gedeeld/pad.rs)
export RUSTFLAGS="--remap-path-prefix=$K=."
# bouw MAP DOELMAP PROGRAMMA NAAM [KENMERKEN]
bouw() { ( cd "$K/$1"; export CARGO_TARGET_DIR=$K/uit/$2; nice cargo build --release --target armv7r-none-eabi --offline ${5:+--features "$5"} 2>&1 | tail -40 | cut -c1-220
  cp "$CARGO_TARGET_DIR/armv7r-none-eabi/release/$3" "$K/uit/code/$4" ); }
bewerk() { INFO_GAP=$INFO_GAP CARGO_PROFILE_RELEASE_OPT_LEVEL=z bouw crate doel xp1rec xp1rec-bewerk "$K_BEWERK"; }          # klein gebouwd (z), want ffboot.bin mag hoogstens 65535 bytes zijn
if [ "${1:-}" != ver ]; then
  INFO_GAP=$INFO_GAP bouw crate doel xp1rec xp1rec-samen "$K_RECEPT"    # met verhoudingen en effecten op dezelfde kaart
fi
[ "$RECEPT_BEWERK" = 0 ] || bewerk                 # samen, en recepten bewerken op de camera (crate/src/blad.rs)
[ "${1:-}" != ver ] || exit 0
bouw bv doel-bv xp1bv xp1bv "$K_BV"
bouw ef doel-ef xp1ef xp1ef "$K_EF"
