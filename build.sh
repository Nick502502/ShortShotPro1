#!/bin/bash
# Builds the SD card of ShortShotPro1 5.0.wild-14 for the Fujifilm X-Pro 1 from YOUR OWN copy of the official firmware 3.82 and your own checkout of rjcalow's project.
#
#   ./build.sh --firmware FPUPDATE.DAT --rjcalow CHECKOUT
#
# Options: --python PYTHON   interpreter with the packages from requirements.txt (default: python3)
#          --from-source     compile the Rust code of 4.6 yourself (needs Rust, see README.md) instead of using the folder prebuilt/
# First 4.6 is built (most of 5.0.wild is 4.6), then wild/build.py makes the card from it.
# Result: build/card. Touches no camera and no SD card. Everything in build/ contains firmware by Fujifilm: do not share it.
set -euo pipefail
stop() { echo "STOP: $*" >&2; exit 1; }
ROOT=$(cd "$(dirname "$(readlink -f "$0")")" && pwd); cd "$ROOT"
case $ROOT in *[[:space:]]*) stop "put this folder in a path without spaces";; esac
DAT= RJ= PYTHON=python3 SOURCE=
while [ $# -gt 0 ]; do
  if [ "$1" = --from-source ]; then SOURCE=1; shift; continue; fi
  [ $# -ge 2 ] || stop "$1 needs a value"
  case $1 in
    --firmware) DAT=$(readlink -f "$2");; --rjcalow) RJ=$(readlink -f "$2");; --python) PYTHON=$2;;
    *) stop "unknown option $1";;
  esac; shift 2
done
[ -n "$DAT" ] && [ -f "$DAT" ] || stop "give your own FPUPDATE.DAT (X-Pro 1, version 3.82) with --firmware"
[ -n "$RJ" ] && [ -d "$RJ/re" ] || stop "give a checkout of github.com/rjcalow/Fujifilm-xpro1-CC-patch with --rjcalow (see README.md)"
case $PYTHON in */*) PYTHON=$(cd "$(dirname "$PYTHON")" && pwd)/$(basename "$PYTHON");; esac
"$PYTHON" -I -c 'import sys; sys.exit(sys.version_info < (3, 10))' || stop "Python 3.10 or newer is needed"
"$PYTHON" -I -c 'import capstone, keystone, numpy, ziglang' 2>/dev/null || stop "Python packages missing: pip install -r requirements.txt"
command -v 7z >/dev/null || stop "7z (7-Zip) not found"
if [ -n "$SOURCE" ]; then REAL_CARGO=$(command -v cargo) || stop "cargo (Rust) not found, see README.md"; export REAL_CARGO
else unset REAL_CARGO; [ -f prebuilt/index.json ] || stop "the folder prebuilt/ is not here: download the zip file of the release, or install Rust and add --from-source"; fi

B=$ROOT/build; W=$B/work; rm -rf "$W" "$B/card"; mkdir -p "$W/uit/code" "$W/stijl/out" "$W/stijl/uit"
for d in basis bron bv crate ef formaat foto gedeeld onze proef py stijl; do cp -r "$d" "$W/"; done; cp bouw_code.sh ccpy.sh "$W/"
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

export MAPNAAM=SHOTPRO; cd "$W"
"$PYTHON" -I onze/reggies_portra.py "$RJCALOW_REPO" bron/RECIPES.TXT "$W/RECIPES.TXT"
echo "1/5 camera code of 4.6"; quiet code ./bouw_code.sh
echo "2/5 recipes";            quiet recipes "$PYTHON" -I py/recept.py maak "$W/RECIPES.TXT" uit/RECEPTEN.BIN
echo "3/5 menu style of 4.6";  quiet style ./stijl/bouw.sh
echo "4/5 4.6 itself";         quiet card ./ccpy.sh onze/bouw.py v4 uit/kaart uit/RECEPTEN.BIN stijl/uit/keten-stijl
cp uit/RECEPTEN.BIN "$W/RECIPES.TXT" uit/kaart/SHOTPRO/; cd "$ROOT"
echo "5/5 5.0.wild (about a minute)"; rc=0
"$PYTHON" -I -B wild/build.py "$DAT" "$W/uit/kaart" "$B/card" || rc=1
[ $rc = 0 ] || { rm -rf "$B/card"; stop "the card was not built, or it is not the tested one; nothing was kept. Please report the lines above"; }
if find "$B/card" -iname '*FPUPDATE*' | grep -q .; then stop "FPUPDATE.DAT must never be on a card"; fi
echo; echo "The card is in build/card. Read MANUAL.md before you use it."
