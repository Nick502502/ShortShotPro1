# ShortShotPro1 5.0.wild-13

**Experimental** custom firmware for the original **Fujifilm X-Pro 1**, for firmware **3.82** only. It starts from an SD card. **Run it from the SD card only. Do not flash it.** It does not write to the firmware in your camera.

This is a test version next to release v4.6 of this project, not a replacement for it. If you want the version that changes the least, use 4.6.

> **Warning: wild-13 has only been tested in an emulator. It has never run on a real camera.** One tester started an earlier build, wild-12, on a real X-Pro 1, and reported problems: see below. The code has full access to the camera. It could freeze it, drain the battery, spoil photos or settings, or do worse. Testing is entirely at your own risk.

## Reported from a real camera, not solved

- **PLAY often did not respond** (wild-12). wild-13 remembers a press of PLAY that would otherwise be lost, and opens playback as soon as it can. This works in the emulator. We do not know whether it solves what the tester saw.
- **The curtain of the hybrid viewfinder got stuck halfway, and the battery ran empty.** We have not found the cause, and we do not know whether 5.0.wild or the camera itself is behind it.

Therefore:

- Use a **full battery**, preferably a newer one.
- **Take the battery out when you are done**, also when the camera is switched off.
- If the battery drains faster than normal, or the viewfinder curtain hangs: switch off, battery out, card out, and tell us what you did just before.

## What is different from 4.6

Everything of 4.6 is in it: film looks, recipes, image sizes, peaking, menu style. See release v4.6 for that list. New:

- MENU, the Q menu, playback and the shooting displays are drawn by our own code. They should look the same. Lists open and close at once instead of sliding, and quick presses are no longer lost.
- **FOCUS CHECK on a button:** hold Fn, down or MACRO for 1.5 seconds and choose FOCUS CHECK. It works with the focus switch on M: the button turns the magnifier on and off, the command dial switches between 3x and 10x.
- A photo with Halation or Grain uses both processor cores.
- Less computing for divisions, copying and filling memory, light metering and the histogram. Counted in the emulator; how much time it saves on a camera is not known.
- The last 1,125 icons that still were Fujifilm's now have drawings in our own style.
- PLAY right after a photo, or while Halation or Grain is being computed, is no longer lost. Pressing another button, or 30 seconds, cancels it.
- If `SHOTPRO/WILD.BIN` is missing or damaged, the camera starts its normal 3.82, with an orange light and WILD NOT READ above the menu.

Removed on purpose: all menu languages except English, IMAGE SEARCH, playback by date, photobook assist, mark for upload, print order and the shop demo. They come back when you start without the card.

## Known problems

- Everything in "Reported from a real camera" above.
- Movies: recording starts, but in the emulator it does not stop and there is no file. 4.6 does the same there, so this says nothing about a real camera. Playing movies and HDMI output were only checked piece by piece.
- Panorama: only the screen was seen, no panorama was made. Multiple exposure was not tried in the emulator either.
- Rare messages and icons were only checked on an overview sheet, not each in its own screen. Old windows now have square corners and grey with orange.
- PLAY pressed while playback is still closing does not count, as with 3.82.
- CUSTOM 1-7 are kept, but no longer show in the menu (as in 4.6).
- Direct printing over USB was not tried.
- Whether it keeps running when you switch off and on again is not known. The start itself may take a few seconds; we do not know how long on a camera.
- Cards of 16 and 32 GB have been seen working with an earlier start-up card on real cameras; larger ones only in the emulator.
- If the camera hangs somewhere, we may have removed too much. Note the screen and the button.

## Tests of this version (emulator only)

- Start with the start-up program of the camera itself, from the card, with normal 3.82 in the camera: all 33 screens of the short test are equal to the same version started from memory, and no block of the firmware was written or erased in any test.
- 123 of 123 photos of the exposure test equal to 3.82.
- PLAY pressed at many moments after a photo, without effects, with Grain and with Halation plus Grain: it opened every time.
- FORMAT, a full card, card taken out, damaged and missing files, bad blocks and card sizes from 4 to 64 GB: all as intended.

This is a much shorter test than the one of 4.6.

## What is not in this package

- **No finished card and no firmware.** You build the card on your own computer from your own copy of the official update file `FPUPDATE.DAT` for the X-Pro 1, version 3.82, from Fujifilm (38,274,200 bytes, SHA-256 `709e26f6dd77e922660010628fb20937b269be871b188b8810eb2cb4d5d33236`). The build checks this file and stops at anything else.
- **No code from [rjcalow's project](https://github.com/rjcalow/Fujifilm-xpro1-CC-patch)**, although the build needs it, for the Classic Chrome values among other things. It has no licence, so nothing of it is copied here. The build reads it from your own download.
- No version to flash, no emulator, no tests. See [ORIGIN.md](ORIGIN.md) for where everything comes from.

Everything in the folder `build/` contains firmware by Fujifilm. **Do not share it, and do not share a finished card.**

## Building the card

You need a Linux computer with Python 3.10 or newer, git and 7-Zip (the command `7z`; on Debian and Ubuntu: `sudo apt install 7zip git python3-venv`). You do not need Rust. Windows (with WSL) and macOS have not been tried. Use a folder without spaces in its path. About 1 GB of disk space.

1. Download `ShortShotPro1-5.0-wild.13.zip` from the release, not "Source code", and unpack it.
2. In that folder:

```sh
python3 -m venv venv
venv/bin/pip install -r requirements.txt
git clone -c core.autocrlf=false https://github.com/rjcalow/Fujifilm-xpro1-CC-patch rjcalow
git -C rjcalow checkout db4dec14369eb32772311e0df8b06d079bfdf745

./build.sh --firmware /path/to/FPUPDATE.DAT --rjcalow rjcalow --python venv/bin/python
```

3. The last lines must say **IDENTICAL to the tested card**. The card is in `build/card`.

- **SAME CODE as the tested card**: also good. Your 7-Zip is another version and packed two files a little differently.
- **NOT the tested card**: the build removes it. Please report the lines you see.

The build first makes 4.6, and then 5.0.wild from it. "Tested card" means the card we ran in the emulator.

Then read [MANUAL.md](MANUAL.md), from the beginning.

SHA-256 of the finished card:

```
43942945b452aea50f71e4e23cbf140f744144dac732a840d09bb21cfa84f55a  ffboot.bin
7661dadc8211ccaaacf2d2de86c612ae8a1e396a784733abe81887785cb19c88  ffsys.bin
c5b848ede9295cc154c039821fcf7f99c007d717d856c9261652e8bc5d3dd22a  SHOTPRO/WILD.BIN
dddc9cf0160c797b413aca04135c408a5fdd841c0c3c659e85aad316bf2989de  SHOTPRO/RECEPTEN.BIN
7d6f4d2fb29d01653798a454fc5fd96a94622d930b7a5a072fb7e78fd490497c  SHOTPRO/RECIPES.TXT
```

### Compiling yourself

With `--from-source` the Rust code of 4.6 is compiled on your computer instead of taken from `prebuilt/`. Install [Rust](https://rustup.rs) and run `rustup toolchain install nightly-2026-10-10 --profile minimal --target armv7r-none-eabi` first. The source of the new parts of 5.0.wild is in `wild/src`, with the commands to compile it; the build itself uses the compiled bytes in `wild/parts`.

## Folders

`wild/` is everything new in 5.0.wild: `build.py` makes the card, `recipe.json` lists for every changed piece where it comes from, `parts/` holds our own bytes, `src/` their source. The other folders are 4.6. Comments and most names in the code are in Dutch.

## Licence

GPL-2.0-only; see [LICENSE](LICENSE). Exceptions, among them the letters (SIL Open Font License 1.1): [LICENSE-NOTES.md](LICENSE-NOTES.md). Credits: [CREDITS.md](CREDITS.md).

Fujifilm, X-Pro1, Classic Chrome, PROVIA, Velvia, ASTIA and other names are trademarks of FUJIFILM Corporation; XPan is a name used by Hasselblad. This project is not affiliated with or endorsed by either.
