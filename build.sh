#!/bin/bash
# Builds the SD cards for the Fujifilm X-Pro 1 from YOUR OWN copy of the official firmware 3.82 and your own checkout of rjcalow's project.
#
#   ./build.sh --firmware FPUPDATE.DAT --rjcalow CHECKOUT
#
# Options: --python PYTHON   interpreter with the packages from requirements.txt (default: python3)
#          --from-source     compile our Rust code yourself (needs Rust, see README.md) instead of using the folder prebuilt/
#          --only testcards | ShortShotPro1
#          --recipes FILE    other recipes than bron/RECIPES.TXT (the result can then not be compared with the tested card)
#          --variant v4rand  4:3 with black borders on the display (not tested as thoroughly)
# Result: build/cards. Touches no camera and no SD card. Everything in build/ contains firmware by Fujifilm: do not share it.
set -euo pipefail
stop() { echo "STOP: $*" >&2; exit 1; }
ROOT=$(cd "$(dirname "$(readlink -f "$0")")" && pwd); cd "$ROOT"
case $ROOT in *[[:space:]]*) stop "put this folder in a path without spaces";; esac
DAT= RJ= RECIPES= PYTHON=python3 VARIANT=v4 SOURCE= ONLY=
while [ $# -gt 0 ]; do
  if [ "$1" = --from-source ]; then SOURCE=1; shift; continue; fi
  [ $# -ge 2 ] || stop "$1 needs a value"
  case $1 in
    --firmware) DAT=$(readlink -f "$2");; --rjcalow) RJ=$(readlink -f "$2");; --recipes) RECIPES=$(readlink -f "$2");; --python) PYTHON=$2;; --variant) VARIANT=$2;; --only) ONLY=$2;;
    *) stop "unknown option $1";;
  esac; shift 2
done
[ -n "$DAT" ] && [ -f "$DAT" ] || stop "give your own FPUPDATE.DAT (X-Pro 1, version 3.82) with --firmware"
[ -n "$RJ" ] && [ -d "$RJ/re" ] || stop "give a checkout of github.com/rjcalow/Fujifilm-xpro1-CC-patch with --rjcalow (see README.md)"
case $VARIANT in v4|v4rand) ;; *) stop "unknown variant $VARIANT";; esac
case $ONLY in ''|testcards|ShortShotPro1) ;; *) stop "--only testcards or --only ShortShotPro1";; esac
case $PYTHON in */*) PYTHON=$(cd "$(dirname "$PYTHON")" && pwd)/$(basename "$PYTHON");; esac
"$PYTHON" -I -c 'import sys; sys.exit(sys.version_info < (3, 10))' || stop "Python 3.10 or newer is needed"
"$PYTHON" -I -c 'import capstone, keystone, ziglang' 2>/dev/null || stop "Python packages missing: pip install -r requirements.txt"
command -v 7z >/dev/null || echo "NOTE: 7z (7-Zip) not found. ffboot.bin will be larger than the tested one; the camera code in it stays the same."
if [ -n "$SOURCE" ]; then REAL_CARGO=$(command -v cargo) || stop "cargo (Rust) not found, see README.md"; export REAL_CARGO
else unset REAL_CARGO; [ -f prebuilt/index.json ] || stop "the folder prebuilt/ is not here: download the zip file of the release, or install Rust and add --from-source"; fi

B=$ROOT/build; W=$B/work; rm -rf "$W" "$B/cards"; mkdir -p "$W/uit/code" "$W/stijl/out" "$W/stijl/uit" "$B/cards"
for d in basis bron bv crate ef formaat foto gedeeld onze proef py stijl testcards; do cp -r "$d" "$W/"; done; cp bouw_code.sh ccpy.sh "$W/"
export PYTHON PYTHONDONTWRITEBYTECODE=1 WORK=$W PATH=$ROOT/tools/bin:$PATH ZIG_GLOBAL_CACHE_DIR=$B/zig ZIG_LOCAL_CACHE_DIR=$B/zig
export FPUPDATE=$DAT RJCALOW_REPO=$W/basis/original STOCK_IMAGE=$W/stijl/ref/stock-ffuser.bin
# build switches of this version; anything set in your own environment is ignored
for v in $(grep -rhoE "(environ(\.get\(|\[)|\bE\.get\(|\bja\(|\bkeus\()'[A-Z0-9_]+'" "$W/onze" "$W/stijl" --include=*.py | grep -oE "[A-Z][A-Z0-9_]{2,}" | sort -u) FN_RECEPTEN RECEPT_BEWERK RECEPT_C EFFECT_FOTO SNEL_SOM MACRO_KNOP RUIS_UIT FILMS_EXTRA PEAK_ROOD PREVIEW_43 INFO_GAP RODE_VRAAG FW_KEUR PAK FONT_WACHT HALF_HERSTEL_HDMI; do
  case $v in FPUPDATE|STOCK_IMAGE|RJCALOW_REPO|PYTHON|WORK|PATH|HOME) ;; *) unset "$v";; esac
done
: # none, all defaults
quiet() { local log=$1; shift; "$@" > "$B/$log.log" 2>&1 || { tail -30 "$B/$log.log" | cut -c1-300 >&2; stop "$log failed, see build/$log.log"; }; }
echo "firmware and checkout"
"$PYTHON" -I tools/prepare.py "$DAT" "$RJ" "$W"

if [ "$ONLY" != ShortShotPro1 ]; then
  echo "test cards"
  STUB=$RJCALOW_REPO/re/work/chain/chain_crumbs.bin
  quiet start-marker "$PYTHON" -I -B "$RJCALOW_REPO/re/tools/build_sdchain.py" "$DAT" "$STUB" "$B/cards/1-start-marker" --crumbs
  quiet read-test "$PYTHON" -I -B "$RJCALOW_REPO/romdump/build_dumpcard.py" "$DAT" "$B/cards/2-read-test"; rm -f "$B/cards/2-read-test/card.txt"
  for c in backup:3-backup:xp1back memory:4-memory-test:xp1meet; do IFS=: read -r d n x <<< "$c"
    export OUT=$W/uit/$d; mkdir -p "$OUT"
    ( cd "$W/testcards/$d/crate"; export CARGO_TARGET_DIR=$OUT/target RUSTFLAGS="--remap-path-prefix=$W/testcards/$d=."; quiet "$d-code" cargo build --release --target armv7r-none-eabi --offline )
    cp "$OUT/target/armv7r-none-eabi/release/$x" "$OUT/$x"; quiet "$d" "$PYTHON" -I -B "$W/testcards/$d/build.py" "$B/cards/$n"
  done
  mkdir -p "$B/cards/4-memory-test/FUJIMOD"; cp testcards/memory/README.TXT "$B/cards/4-memory-test/FUJIMOD/"
fi

if [ "$ONLY" != testcards ]; then
  export MAPNAAM=SHOTPRO; C=$B/cards/ShortShotPro1; cd "$W"
  if [ -z "$RECIPES" ]; then RECIPES=$W/RECIPES.TXT; "$PYTHON" -I onze/reggies_portra.py "$RJCALOW_REPO" bron/RECIPES.TXT "$RECIPES"; fi
  echo "camera code"; quiet code ./bouw_code.sh
  echo "recipes";     quiet recipes "$PYTHON" -I py/recept.py maak "$RECIPES" uit/RECEPTEN.BIN
  echo "menu style";  quiet style ./stijl/bouw.sh
  echo "card";        quiet card ./ccpy.sh onze/bouw.py "$VARIANT" uit/kaart uit/RECEPTEN.BIN stijl/uit/keten-stijl
  mkdir -p "$C/$MAPNAAM"; cp uit/kaart/ffboot.bin uit/kaart/ffsys.bin "$C/"; cp "uit/kaart/$MAPNAAM/STIJL.BIN" uit/RECEPTEN.BIN "$C/$MAPNAAM/"; cp "$RECIPES" "$C/$MAPNAAM/RECIPES.TXT"; cd "$ROOT"
fi
if find "$B/cards" -iname '*FPUPDATE*' | grep -q .; then stop "FPUPDATE.DAT must never be on a card"; fi
echo; rc=0; "$PYTHON" -I tools/verify.py "$B/cards" $(ls "$B/cards") || rc=$?
echo; echo "The cards are in build/cards. Read MANUAL.md before you use one."; [ $rc != 1 ] || exit 1
