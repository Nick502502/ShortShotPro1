# ShortShotPro1 5.0.wild-14

**Experimental** custom firmware for the original **Fujifilm X-Pro 1**, for firmware **3.82** only. It starts from an SD card. **Run it from the SD card only. Do not flash it.** It does not write to the firmware in your camera.

5.0.wild replaces the 4.x versions of this project, which are no longer developed or fixed. It is still a test version.

> **Warning: wild-14 has only been tested in an emulator. It has not run on a real camera yet.** The version before it, wild-13, ran well on one real X-Pro 1, the maintainer's own. That is one camera and one day. An older build, wild-12, gave problems on another tester's camera: see below. The code has full access to the camera. It could freeze it, drain the battery, spoil photos or settings, or do worse. Testing is entirely at your own risk.

## Reported from real cameras

- **wild-13 ran well** on the maintainer's X-Pro 1 (31 December 2026). It was not checked point by point.
- **PLAY often did not respond** (wild-12, another camera). Since wild-13 a press of PLAY that would otherwise be lost is remembered, and playback opens as soon as it can. We do not know whether that solves what this tester saw.
- **The curtain of the hybrid viewfinder got stuck halfway, and the battery ran empty** (wild-12, the same camera). We have not found the cause, and we do not know whether 5.0.wild or the camera itself is behind it.

Therefore:

- Use a **full battery**, preferably a newer one.
- **Take the battery out when you are done**, also when the camera is switched off.
- If the battery drains faster than normal, or the viewfinder curtain hangs: switch off, battery out, card out, and tell us what you did just before.

## New in wild-14, compared with wild-13

- **STANDARD** has a new, simpler bar at the bottom: exposure value, shutter speed, aperture, ISO and battery. The letter P/A/S/M, the distance scale and the exposure scale are gone from this view. Electronic level, battery and exposure scale can each be switched on or off.
- **CUSTOM can be arranged on the camera itself**, in DISP. CUSTOM SETTING, EVF/LCD: 34 lines, three layouts and Reset custom. The dark strip at the top is gone.
- New letters (Lato) in the live view, and a new battery icon.
- **Focus aid** for manual focus: a small bar under the focus frame, in the optical viewfinder, the electronic viewfinder and on the LCD. It fills up as the contrast rises and turns green when you are back at the sharpest point. Also with lenses without contacts. **Green is a hint, not a guarantee**: the magnifier decides.
- **OVF frame distance:** the bright frame for a chosen distance, 1 m to infinity (lens without contacts), or no bright frames at all.
- Holding the command dial for the magnifier now always ends when you let go. It also works after you moved the focus frame; in wild-13 it did nothing then.
- Without lens contacts, the brightness of the display in the optical viewfinder now follows the light.

How to use all this is in [MANUAL.md](MANUAL.md).

## What 5.0.wild adds to 4.6

Everything of 4.6 is in it: film looks, recipes, image sizes, peaking, menu style. The text of release v4.6 has that list. Besides the points above:

- MENU, the Q menu, playback and the shooting displays are drawn by our own code. Lists open and close at once instead of sliding, and quick presses are no longer lost.
- **FOCUS CHECK on a button:** hold Fn, down or MACRO for 1.5 seconds and choose FOCUS CHECK. It works with the focus switch on M: the button turns the magnifier on and off, the command dial switches between 3x and 10x.
- A photo with Halation or Grain uses both processor cores.
- Less computing for divisions, copying and filling memory, light metering and the histogram. Counted in the emulator; how much time it saves on a camera is not known.
- The last 1,125 icons that still were Fujifilm's now have drawings in our own style.
- PLAY right after a photo, or while Halation or Grain is being computed, is no longer lost. Pressing another button, or 30 seconds, cancels it.
- If `SHOTPRO/WILD.BIN` is missing or damaged, the camera starts its normal 3.82, with an orange light and WILD NOT READ above the menu.

Removed on purpose: all menu languages except English, IMAGE SEARCH, playback by date, photobook assist, mark for upload, print order and the shop demo. They come back when you start without the card.

## Known problems

- The reports about PLAY, the curtain and the battery above.
- **Focus aid works only with the focus frame in the middle.** The camera always measures there in manual focus. With the frame elsewhere there is no bar. It turns yellow with very busy or very bright subjects: then it cannot say anything. How well green matches real sharpness has not been measured on a camera.
- RESET in the camera menu does not reset our own lines in DISP. CUSTOM SETTING. Use Reset custom for the CUSTOM view, and set the lines Standard, OVF frame distance and Focus aid yourself.
- OVF frame distance on Off also hides the frame for 16:9 and 1:1 in the optical viewfinder: it is the same frame.
- The first press of MENU within about a second after DISP does not count. Normal 3.82 does the same.
- Without contacts, CUSTOM shows no aperture and STANDARD shows F0.
- After a photo with manual focus in the optical viewfinder (lens with contacts), the camera did not go to sleep in the emulator. Set the switch to off when you are done.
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
- 123 of 123 photos of the exposure test equal to 3.82; 10 photos in P, S, A and M equal to wild-13.
- Every line of the new setting page: the choice is shown, used, and still there after switching off and after a cold start.
- Magnifier, viewfinder curtain, half press, photos and sleep, with and without lens contacts, with random sequences of buttons: no freeze.
- One hour of camera time next to wild-13: no freeze.
- Focus aid: only with made-up series of measurements. In those it was green by mistake 3 to 6 times less often than a first version.
- FORMAT, a full card, card taken out, damaged and missing files, bad blocks and card sizes from 4 to 64 GB: all as intended.

Not possible to check in the emulator: a real panorama, stopping and playing movies, flash, the real curtain, and real sharpness.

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
a17c068067ec6298373b0674e69131de03b3b1741b8101fe6313b54b6c9b4258  ffboot.bin
7661dadc8211ccaaacf2d2de86c612ae8a1e396a784733abe81887785cb19c88  ffsys.bin
ca34e99505d53fff44c74a20df220f44dc31ed0b741f4207a874a8bd7e77bcc4  SHOTPRO/WILD.BIN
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
