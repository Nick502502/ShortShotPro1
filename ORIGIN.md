# Where everything comes from

| Part | Origin | In this repository? |
|---|---|---|
| Camera code (`crate/`, `bv/`, `ef/`, `foto/`, `formaat/`, `gedeeld/`, `stijl/patch`, `stijl/crate`, `stijl/keten`, `testcards/*/crate`), and the scripts in `stijl/`, `py/`, `testcards/` and `tools/` | written for this project | yes |
| Icons and other drawings (`stijl/iconen`, `stijl/hud`, `bv/xpan.gvff`) | drawn for this project. From Fujifilm's originals only the size of the box and the position in it were measured | yes |
| Letters (`stijl/letters/outline_*.json`, and letters inside the drawings) | Lato Light and Lato Regular 2.015 by Lukasz Dziedzic, converted | yes, under the SIL Open Font License |
| Color values of Classic Neg., Nostalgic Neg., Eterna, Bleach Bypass and Reala Ace (`crate/src/filmdata.rs`) | calculated for this project from color patches in [bastibe/Darktable-Film-Simulation-Panel](https://github.com/bastibe/Darktable-Film-Simulation-Panel), commit d6effd5; its README places the code in the public domain. No file of it is included | only our own results |
| Tone curve of Acros (same file) | brightness relation measured for this project in a published comparison picture by Fujifilm; the picture is not included | only our own results |
| `onze/`, `testcards/*/build.py` | written for this project, but as an extension of the classes in rjcalow's project; do nothing without it | yes |
| `onze/engine_edits.json` | our own additions to three files of rjcalow's project: only the text we added and where it goes, none of the original lines | yes |
| Start-up from SD (stub, chain, power-on fix), hook mechanism, menu page mechanism, Classic Chrome values and texts, EXIF labels, RAW CONVERSION entry, USB read operation. Test cards 1 and 2 are entirely that project's own cards | [rjcalow/Fujifilm-xpro1-CC-patch](https://github.com/rjcalow/Fujifilm-xpro1-CC-patch), commit db4dec1 | **no**, read from your own checkout |
| Method for extra film simulation rows, values of the recipe "Reggie's Portra" | simonjardine, pull request #3 of that project | **no**, read from your own checkout |
| Firmware, fonts, icons and texts of the camera | FUJIFILM Corporation | **no**, read from your own `FPUPDATE.DAT` |

Code of fujimod / openfugaku-tools (GPL-2.0) is not used here. During development its tools were used for comparison, among other things for the table of firmware sections in `tools/firmware_image.py`; the code in that file was written separately.

Numbers in the code such as `0xe92d48f0` are single instructions of the original firmware. They are used to check, before anything is changed, that the right firmware is there. Numbers such as `0x79e258` are addresses in it, and numbers such as `0x42d` are the numbers of its menu texts; the texts themselves are not here. `gedeeld/instelnummers.json` and `gedeeld/contextwoorden.json` are lists of numbers only: which setting numbers, and which places in the data of a photo, the original firmware uses. Our own scripts found them, and the build stops if we would use one of them. `stijl/py/punten_gekeurd.json` holds shortened checksums of our own drawings.

## The folder prebuilt/ in the release

It holds the compiled form of the camera code listed first in the table, nothing else: no `ffboot.bin`, no menu style file, no start-up code. How it was checked:

- Every run of 8 bytes or more that also occurs anywhere in `FPUPDATE.DAT` (as it is, inverted, or unpacked) was cut out, apart from filler of fewer than four different byte values. `prebuilt/index.json` says from which place in your own file the build puts them back. Most are pairs of machine instructions that every compiler makes; the longest is a list of menu text numbers.
- Compared with everything in rjcalow's project, including the machine code it puts on a card, no run of 28 bytes (seven instructions) or more is the same. The shorter ones are standard sequences such as saving and restoring registers.

## What does not work without rjcalow's project

Nothing starts at all: there is no `ffboot.bin` without it. That project has no licence, so permission is needed before its code may be shared or built upon in public. To become independent, the start-up stub, the hook mechanism and the menu page would have to be written from scratch, and the Classic Chrome values would have to be measured separately.
