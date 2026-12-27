#!/usr/bin/env bash
# bouw.sh : code (blob.bin) en gegevens (data.bin) van de menustijl -> uit/keten-stijl. onze/stijl.py maakt er STIJL.BIN van. Raakt geen camera of kaart aan.
set -euo pipefail; S=$(dirname "$(readlink -f "$0")"); U=$S/uit/keten-stijl
rm -rf "$U"; mkdir -p "$S/out" "$S/uit"; export INSTELLINGEN=$S/out/instellingen.json STAP=$S/out/stap.json
python3 -I "$S/plaats.py" "$INSTELLINGEN"
"$S/py.sh" py/bouwdata.py "$S/out/data.bin" > "$S/out/bouwdata.log"
"$S/py.sh" py/stap.py "$STAP"          # getallen uit de tekeningen die de code nodig heeft
"$S/py.sh" pipeline.py "$S/patch/dunne-ui" "$S/ref/stock-ffuser.bin" "$U" "$S/out/data.bin" "$S/../basis/testbank/plan.json" "$S/crate" "$S/target"
cp "$S/out/data.json" "$U/"
