# ShortShotPro1 5.0.wild-15

Custom firmware for the original **Fujifilm X-Pro 1**, for firmware **3.82** only. It adds film looks, recipes, focus aids, configurable buttons and a new shooting display.

- **It starts from an SD card. Nothing is flashed.** Take the card and the battery out, and the camera starts with its normal firmware.
- **It is an experimental test version.** Run it from the SD card only; do not flash it.
- **Download:** [release v5.0-wild.15](https://github.com/Nick502502/ShortShotPro1/releases/tag/v5.0-wild.15). You build the card yourself, from your own copy of Fujifilm's official update file.
- **How to use it:** [MANUAL.md](MANUAL.md).

> **Warning: wild-15 runs well on one real X-Pro 1 (the maintainer's). That is one camera and one evening.** The long test round in the emulator is still running. An older build, wild-12, gave problems on another tester's camera: see below. The code has full access to the camera. It could freeze it, drain the battery, spoil photos or settings, or do worse. Testing is entirely at your own risk.

**Do you use wild-13 or wild-14?** There, Reset in the Set-up menu freezes the camera when one of our own film simulations is selected. wild-15 fixes that.

![Six screens: standard view, custom view, peaking, film simulations, recipes and the Extra page](docs/screenshots/overview.png)

Screens from the emulator, with our own test picture in the live view. More under [Screenshots](#screenshots).

## New in wild-15, compared with wild-14

**Buttons and dial**

- **Shutter speed with the command dial**, in 1/3 stops, in S and M. The range is the one left and right had before. Pressing the dial is still the magnifier.
- **Left and right are now two separate function buttons** (Selector left and Selector right in FUNCTION (Fn) SETTING), with the same choices as Fn. **Both start at Off.** Choose Shutter speed to get the old behaviour back.
- **Playback: zoom with the command dial**, right to zoom in, left to zoom out. Browsing is now on left and right only.

**Shooting display**

- The shutter speed is always shown, also when the camera chooses it, not only on a half press.
- AUTO ISO shows its upper limit, for example **ISO A3200**. A half press shows the ISO the camera picked.
- DISP. CUSTOM SETTING is split by view: Standard view, Custom view and Optical finder, each with only its own lines.
- STANDARD: **Text size** (Large, Medium, Small) for the bar at the bottom. It starts at Medium, slightly smaller than in wild-14. The MF sign is gone from this view.
- The battery icon stays visible during a half press.
- Focus aid is now only in the optical viewfinder. It starts at Off, also when you come from wild-14.

**Fixed**

- **Reset in the Set-up menu froze the camera** (black screen, battery out) when one of our own film simulations, or a recipe with one, was selected. This was in wild-13 and wild-14.
- Reset now also resets our own display settings. Your list of recipes stays.
- The bar at the bottom turned solid black with the electronic level on while the image runs behind the bar.
- A half press now closes the magnifier when SHOOT WITHOUT LENS is OFF. The camera still takes no photo then, as in 3.82.

## What 5.0.wild can do

- **Film simulations:** Classic Chrome, Classic Neg., Nostalgic Neg., Eterna, Bleach Bypass, Reala Ace and Acros. Approximations based on measurements, not copies of Fujifilm's.
- **Recipes:** up to 64 on the card; make, edit, rename, copy and delete them on the camera.
- **Halation and Grain** in RAW CONVERSION and on normal photos, **NOISE REDUCTION Off**.
- **Manual focus:** red peaking, FOCUS CHECK on a button, a magnifier for the optical viewfinder while you hold the command dial, and a focus aid there.
- **Lenses without contacts:** bright frame for a chosen distance, and lens corrections for Lens 5 and 6.
- **Image sizes** L 4:3 and L XPan, a 4:3 preview, and a black and white live view with a color photo.
- **Exposure compensation in M with AUTO ISO.**
- **Shooting display:** a simple STANDARD view, and a CUSTOM view you arrange on the camera.
- **Redrawn menus, icons and shooting screens:** MENU, the Q menu, playback and the shooting displays are drawn by our own code. Lists open and close at once, and quick presses are no longer lost.
- PLAY right after a photo, or while Halation or Grain is being computed, is remembered. Pressing another button, or 30 seconds, cancels it.
- FORMAT can keep ShortShotPro1 on the card.
- If `SHOTPRO/WILD.BIN` is missing or damaged, the camera starts its normal 3.82, with an orange light and WILD NOT READ above the menu.

Removed on purpose: all menu languages except English, IMAGE SEARCH, playback by date, photobook assist, mark for upload, print order and the shop demo. They come back when you start without the card.

## Screenshots

Screens from the emulator, with our own test picture in the live view.

![Eight screens: optical viewfinder, electronic level, quick menu, edit a recipe, display settings, custom view settings, button setting and zoom in playback](docs/screenshots/viewfinder-menus.png)

Each screen by itself, in the size of the camera:

- [Standard view, small text, automatic ISO up to 3200](docs/screenshots/01-standard.png)
- [Custom view with grid, scales and large values](docs/screenshots/02-custom.png)
- [Standard view with the electronic level](docs/screenshots/03-standard-level.png)
- [Manual focus with red peaking](docs/screenshots/04-manual-focus-peaking.png)
- [Film simulation list with the added films](docs/screenshots/05-film-simulation.png)
- [Recipes, read from the SD card](docs/screenshots/06-recipes.png)
- [Editing a recipe in the camera](docs/screenshots/07-edit-recipe.png)
- [The Extra page: halation, grain, peaking and more](docs/screenshots/08-extra-menu.png)
- [Display custom setting, split by view](docs/screenshots/09-display-custom-setting.png)
- [Settings of the custom view](docs/screenshots/10-custom-view-settings.png)
- [Choose what the left selector button does](docs/screenshots/11-selector-left-setting.png)
- [Choose what the right selector button does](docs/screenshots/12-selector-right-setting.png)
- [Quick menu with a recipe active](docs/screenshots/13-quick-menu.png)
- [Zoomed in on a photo with the command dial](docs/screenshots/14-playback-zoom.png)
- [Overlay of the optical viewfinder, 800 x 600. The scene itself is seen through the glass](docs/screenshots/15-optical-viewfinder.png)

## Reported from real cameras

- **wild-15 runs well** on the maintainer's X-Pro 1 (31 December 2026). Tried there: updating with the recipes kept, zooming and shutter speed with the command dial, the magnifier, left and right as buttons, ISO A3200, the electronic level with the bar, and DISP. CUSTOM SETTING.
- **wild-13 and wild-14** ran on the same camera. The black bar and some other points fixed in wild-15 were found there.
- **PLAY often did not respond** (wild-12, another camera). Since wild-13 a press of PLAY that would otherwise be lost is remembered. We do not know whether that solves what this tester saw.
- **The curtain of the hybrid viewfinder got stuck halfway, and the battery ran empty** (wild-12, the same camera). We have not found the cause, and we do not know whether 5.0.wild or the camera itself is behind it.
- **Test cards of 4.6** (start marker, backup, memory test) worked on a third X-Pro 1, with a 32 GB card. ShortShotPro1 itself was not tried on it yet.

Therefore:

- Use a **full battery**, preferably a newer one.
- **Take the battery out when you are done**, also when the camera is switched off.
- If the battery drains faster than normal, or the viewfinder curtain hangs: switch off, battery out, card out, and tell us what you did just before.

## Known problems

- The reports about PLAY, the curtain and the battery above.
- **The shutter speed that is always shown is an estimate.** Without lens contacts it was within 1/4 stop of the half-press value in the emulator. In very low light, or in bright light with an AF lens, it can be further off. The value on a half press is the right one. In the dark, shutter speed and aperture can be red in P and A without a half press.
- **Lens with contacts but without an aperture ring:** the command dial sets the aperture there. Put Selector left and right on Shutter speed to change the shutter speed in 1/3 stops.
- **MACRO held down while the selector is locked** (long press on MENU/OK) still opens the list of functions, or does what you put on that button. This has been so since 4.5.
- Optical viewfinder: if you turn the command dial one click just before you press it, that click is taken back only when the magnifier closes, or not at all with the focus switch on S or C. A photo taken from the magnifier can then be 1/3 stop off. A half press within about 0.4 seconds after the magnifier opens there does not close it.
- **Focus aid works only with the focus frame in the middle.** The camera always measures there in manual focus. It turns yellow with very busy or very bright subjects: then it cannot say anything. How well green matches real sharpness has not been measured on a camera. The magnifier decides.
- In a long random button test in the emulator, with a lens with contacts, the viewfinder lever stopped responding in the electronic viewfinder. wild-14 does the same in that test. The cause is not known, and it has not been seen on a real camera.
- Frame distance on Off also hides the frame for 16:9 and 1:1 in the optical viewfinder: it is the same frame.
- The first press of MENU within about a second after DISP does not count. Normal 3.82 does the same.
- Without contacts, CUSTOM shows no aperture and STANDARD shows F0.
- After a photo with manual focus in the optical viewfinder (lens with contacts), the camera did not go to sleep in the emulator. Set the switch to off when you are done.
- Movies: recording starts, but in the emulator it does not stop and there is no file. 4.6 does the same there, so this says nothing about a real camera. Playing movies and HDMI output were only checked piece by piece.
- Panorama: only the screen was seen, no panorama was made. Multiple exposure, flash and direct printing over USB were not or only partly tried.
- Rare messages and icons were only checked on an overview sheet, not each in its own screen. Old windows now have square corners and grey with orange.
- PLAY pressed while playback is still closing does not count, as with 3.82.
- CUSTOM 1-7 are kept, but no longer show in the menu (as in 4.6).
- Cards of 16 and 32 GB have been seen working with an earlier start-up card on real cameras; larger ones only in the emulator.
- If the camera hangs somewhere, we may have removed too much. Note the screen and the button.

## Tests of this version in the emulator

- 123 of 123 photos of the exposure test equal to 3.82.
- Start with the start-up program of the camera itself, from the card, with normal 3.82 in the camera: no block of the firmware was written or erased in any test that counts this. 32 of the 33 screens of the short test are equal to the same version started from memory; the other one differs only in the color of two values, and only without light.
- Shutter speed with the dial gives the same steps as left and right did in 3.82, in every position tested. Left and right as buttons do the same as Fn, for every choice.
- Reset with each of our nine film choices selected: no freeze.
- No line of the three setting pages changes anything outside its own view, and your choices are still there after switching off and after a cold start.
- Zooming with the dial: every step the same as with the zoom buttons; random sequences without a freeze.
- FORMAT, a full card, card taken out, damaged and missing files, bad blocks and card sizes, a half-copied update, and updating from wild-14 and back: all as intended.

The long round with random buttons is still running. Not possible to check in the emulator: a real panorama, stopping and playing movies, flash, the real curtain, and real sharpness.

## What is not in this package

- **No finished card and no firmware.** You build the card on your own computer from your own copy of the official update file `FPUPDATE.DAT` for the X-Pro 1, version 3.82, from Fujifilm (38,274,200 bytes, SHA-256 `709e26f6dd77e922660010628fb20937b269be871b188b8810eb2cb4d5d33236`). The build checks this file and stops at anything else.
- **No code from [rjcalow's project](https://github.com/rjcalow/Fujifilm-xpro1-CC-patch)**, although the build needs it, for the Classic Chrome values among other things. It has no licence, so nothing of it is copied here. The build reads it from your own download.
- No version to flash, no emulator, no tests. See [ORIGIN.md](ORIGIN.md) for where everything comes from.

Everything in the folder `build/` contains firmware by Fujifilm. **Do not share it, and do not share a finished card.**

## Building the card

You need a Linux computer with Python 3.10 or newer, git and 7-Zip (the command `7z`; on Debian and Ubuntu: `sudo apt install 7zip git python3-venv`). You do not need Rust. Windows (with WSL) has not been tried, and neither has macOS for 5.0.wild. (One tester built 4.6 on a Mac with Apple Silicon; the Python package `keystone-engine` needed the library from `brew install keystone` there.) Use a folder without spaces in its path. About 1 GB of disk space.

1. Download `ShortShotPro1-5.0-wild.15.zip` from the [release](https://github.com/Nick502502/ShortShotPro1/releases/tag/v5.0-wild.15), not "Source code", and unpack it.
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

The build first makes 4.6, and then 5.0.wild from it. "Tested card" means the card we ran in the emulator; the same version runs on the maintainer's camera.

Then read [MANUAL.md](MANUAL.md), from the beginning.

SHA-256 of the finished card:

```
9f28b2976275d42991b1423155176d280749ad1e65dc5ebc2819803434be78f6  ffboot.bin
7661dadc8211ccaaacf2d2de86c612ae8a1e396a784733abe81887785cb19c88  ffsys.bin
975dae9236632dd0f6235e6dece3c64ca1846d07d768b4e382563cee1ee59653  SHOTPRO/WILD.BIN
dddc9cf0160c797b413aca04135c408a5fdd841c0c3c659e85aad316bf2989de  SHOTPRO/RECEPTEN.BIN
7d6f4d2fb29d01653798a454fc5fd96a94622d930b7a5a072fb7e78fd490497c  SHOTPRO/RECIPES.TXT
```

### Compiling yourself

With `--from-source` the Rust code of 4.6 is compiled on your computer instead of taken from `prebuilt/`. Install [Rust](https://rustup.rs) and run `rustup toolchain install nightly-2026-10-10 --profile minimal --target armv7r-none-eabi` first. The source of the new parts of 5.0.wild is in `wild/src`, with the commands to compile it; the build itself uses the compiled bytes in `wild/parts`.

## Folders

`wild/` is everything new in 5.0.wild: `build.py` makes the card, `recipe.json` lists for every changed piece where it comes from, `parts/` holds our own bytes, `src/` their source. The other folders are 4.6. Comments and most names in the code are in Dutch.

## Older versions

| Version | State |
|---|---|
| [5.0.wild-14](https://github.com/Nick502502/ShortShotPro1/releases/tag/v5.0-wild.14), [5.0.wild-13](https://github.com/Nick502502/ShortShotPro1/releases/tag/v5.0-wild.13) | replaced by wild-15. Reset can freeze the camera, see the top of this page |
| [4.6](https://github.com/Nick502502/ShortShotPro1/releases/tag/v4.6), [4.5](https://github.com/Nick502502/ShortShotPro1/releases/tag/v4.5), [4.4](https://github.com/Nick502502/ShortShotPro1/releases/tag/v4.4) | deprecated: no longer developed or fixed. The source of 4.6, with its test cards, is under the tag [v4.6](https://github.com/Nick502502/ShortShotPro1/tree/v4.6) |

## Licence

GPL-2.0-only; see [LICENSE](LICENSE). Exceptions, among them the letters (SIL Open Font License 1.1): [LICENSE-NOTES.md](LICENSE-NOTES.md). Credits: [CREDITS.md](CREDITS.md).

Fujifilm, X-Pro1, Classic Chrome, PROVIA, Velvia, ASTIA and other names are trademarks of FUJIFILM Corporation; XPan is a name used by Hasselblad. This project is not affiliated with or endorsed by either.
