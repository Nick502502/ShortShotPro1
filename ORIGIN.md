# Where everything comes from

5.0.wild-15 is 4.6 plus the folder `wild/`. The build makes 4.6 first, so everything 4.6 needs is needed here too.

## New in 5.0.wild (`wild/`)

`wild/recipe.json` lists every changed piece of the firmware and where the build gets it. There are three kinds:

1. **Read from your own files**: from your `FPUPDATE.DAT`, or from the 4.6 that was just built on your computer.
2. **Filled** with a fixed value: places where code of the camera was removed.
3. **Our own bytes**, in `wild/parts`:

| Part | Origin |
|---|---|
| `menu`, `play`, `shooting` | written for this project in Rust. Source in `wild/src`; compiled again, it gives exactly these bytes |
| `startup` | written for this project in C and ARM assembly: start from the card and put the changes in place. Source in `wild/src/startup` |
| `focusaid` | written for this project in Rust: focus aid, magnifier, distance frame and brightness in the optical viewfinder. Source in `wild/src/focusaid`; compiled again, it gives exactly these bytes |
| `dial`, `selector`, `dialzoom`, `reset` | written for this project in Rust: shutter speed with the command dial, left and right as buttons, zoom with the dial in playback, and Reset for our own display settings. Source in `wild/src`; compiled again, it gives exactly these bytes, apart from a few places that the Python file next to it fills in |
| `halfpress` | written for this project in ARM assembly: a half press closes the magnifier. Source in `wild/src/halfpress` |
| `liveletters` | letters, numbers, words and battery of the shooting display. The letters are Lato Regular (SIL Open Font License), converted; the edge around them and the battery are drawn for this project. Source in `wild/src/letters` |
| `speed`, `playkey`, `focuscheck` | written for this project in ARM assembly. Source in `wild/src`, except two small routines that are changed in the middle of routines of the camera |
| `icons`, `icontable` | drawn for this project, with letters from Lato (SIL Open Font License). From Fujifilm's originals only the size of the box and the position in it were measured. Source in `wild/src/icons` |
| `tables`, `addresses`, `removed-screens` | single words: new jump targets, addresses, and numbers that say what to show or skip |

**Panels, bars and frames** (484 picture numbers) are not in this package. They are plain rectangles whose places follow the originals of the camera. `wild/windows.py` measures those places in your own firmware file and writes the rectangles in our colors.

**Still from the camera:** 658 small signs in the symbol font of the camera, which some screens use, are the same as in 3.82. They are not in this package; they stay in, or come from, your own firmware.

How the parts were checked:

- Every run of 8 bytes or more that also occurs anywhere in `FPUPDATE.DAT` (as it is, inverted, or unpacked) was taken out, apart from filler of fewer than four different values. The same for tables of small numbers from 16 bytes on, and for code of the camera at another place with the same jumps, from five instructions on. The build reads those pieces from your own file.
- Compared with the code of the camera with all addresses, jump distances and small numbers ignored: the longest run that is the same is 8 instructions (7 to 8 instructions occurs 15 times; these are ordinary sequences such as setting a value and calling a function).
- The outlines of our icons and letters, also those of 4.6 in the shooting display, were compared with those of the camera, independent of place, size and color: none of our 12,705 outlines of seven points or more is the same as one of the 5,709 of the camera.
- Compared with rjcalow's project, including the machine code it puts on a card: no run of 28 bytes (seven instructions) or more is the same.

The screens in `menu`, `play` and `shooting`, and the buttons in `dial`, `selector` and `dialzoom`, had to look and work as before. We read how the camera's own code behaves and wrote ours to do the same. The numbers of pictures and texts, and the places on the screen, therefore follow the camera. The texts and pictures themselves are not here. The words on our own setting pages (such as "Shutter speed", "White balance" or "Dynamic range") are ordinary names of camera settings, typed by us; some of them are also the names in the menu of the camera.

Numbers in the code such as `0x1432574` are addresses in the original firmware.

## 4.6 (all other folders)

| Part | Origin | In this repository? |
|---|---|---|
| Camera code (`crate/`, `bv/`, `ef/`, `foto/`, `formaat/`, `gedeeld/`, `stijl/patch`, `stijl/crate`, `stijl/keten`), and the scripts in `stijl/`, `py/` and `tools/` | written for this project | yes |
| Icons and other drawings (`stijl/iconen`, `stijl/hud`, `bv/xpan.gvff`) | drawn for this project. From Fujifilm's originals only the size of the box and the position in it were measured | yes |
| Letters (`stijl/letters/outline_*.json`, and letters inside the drawings) | Lato Light and Lato Regular 2.015 by Lukasz Dziedzic, converted | yes, under the SIL Open Font License |
| Color values of Classic Neg., Nostalgic Neg., Eterna, Bleach Bypass and Reala Ace (`crate/src/filmdata.rs`) | calculated for this project from color patches in [bastibe/Darktable-Film-Simulation-Panel](https://github.com/bastibe/Darktable-Film-Simulation-Panel), commit d6effd5; its README places the code in the public domain. No file of it is included | only our own results |
| Tone curve of Acros (same file) | brightness relation measured for this project in a published comparison picture by Fujifilm; the picture is not included | only our own results |
| `onze/` | written for this project, but as an extension of the classes in rjcalow's project; do nothing without it | yes |
| `onze/engine_edits.json` | our own additions to three files of rjcalow's project: only the text we added and where it goes, none of the original lines | yes |
| Start-up from SD (stub, chain, power-on fix), hook mechanism, menu page mechanism, Classic Chrome values and texts, EXIF labels, RAW CONVERSION entry | [rjcalow/Fujifilm-xpro1-CC-patch](https://github.com/rjcalow/Fujifilm-xpro1-CC-patch), commit db4dec1 | **no**, read from your own checkout |
| Method for extra film simulation rows, values of the recipe "Reggie's Portra" | simonjardine, pull request #3 of that project | **no**, read from your own checkout |
| Firmware, fonts, icons and texts of the camera | FUJIFILM Corporation | **no**, read from your own `FPUPDATE.DAT` |

Code of fujimod / openfugaku-tools (GPL-2.0) is not used here. During development its tools were used for comparison, among other things for the table of firmware sections in `tools/firmware_image.py`; the code in that file was written separately.

Numbers in the code such as `0xe92d48f0` are single instructions of the original firmware. They are used to check, before anything is changed, that the right firmware is there. Numbers such as `0x79e258` are addresses in it, and numbers such as `0x42d` are the numbers of its menu texts; the texts themselves are not here. `gedeeld/instelnummers.json` and `gedeeld/contextwoorden.json` are lists of numbers only: which setting numbers, and which places in the data of a photo, the original firmware uses. Our own scripts found them, and the build stops if we would use one of them. `stijl/py/punten_gekeurd.json` holds shortened checksums of our own drawings.

### The folder prebuilt/ in the release

It holds the compiled form of the camera code listed first in the table, nothing else: no `ffboot.bin`, no menu style file, no start-up code. How it was checked:

- Every run of 8 bytes or more that also occurs anywhere in `FPUPDATE.DAT` (as it is, inverted, or unpacked) was cut out, apart from filler of fewer than four different byte values. `prebuilt/index.json` says from which place in your own file the build puts them back. Most are pairs of machine instructions that every compiler makes; the longest is a list of menu text numbers.
- Compared with everything in rjcalow's project, including the machine code it puts on a card, no run of 28 bytes (seven instructions) or more is the same. The shorter ones are standard sequences such as saving and restoring registers.

## What still needs rjcalow's project

The build makes 4.6 first, and 4.6 is an extension of that project. From there 5.0.wild gets, among other things, the Classic Chrome values, the menu page mechanism, the small file `ffsys.bin` and the values of one recipe. The start-up code of 4.6 is not on the finished card any more; 5.0.wild has its own. That project has no licence, so permission is needed before its code may be shared or built upon in public.
