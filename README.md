# ShortShotPro1 4.5

Custom firmware for the original **Fujifilm X-Pro 1**, for firmware **3.82** only. It starts from an SD card. Nothing is flashed: take the card and the battery out, and the camera starts with its normal firmware.

> **Warning: this is barely tested on real cameras.** One tester reports that an earlier preview build of 4.4 starts and takes normal photos on a real X-Pro 1. Nothing else has been reported from a real camera: not the recipes, Grain, Halation, panorama or movies, and we do not know which lens was used. **This release has not run on a real camera yet**, and everything new in 4.5 has only been tried in an emulator. This exact card has not been through a complete round of our own tests either: see "Testing" below. The code has full access to the camera. It could freeze it, spoil photos or settings, or do worse. Testing is entirely at your own risk. Run the test cards first and stop if one of them fails.

## Features

### Film looks
- **Classic Chrome** as an eleventh film simulation: in the shooting menu, the Q menu, film simulation bracketing and RAW CONVERSION.
- **Six more film simulations**: Classic Neg., Nostalgic Neg., Eterna, Bleach Bypass, Reala Ace and Acros (also +Ye, +R, +G). These are **approximations based on measurements, not copies of Fujifilm's**. By our own calculation Eterna and Bleach Bypass come closest; Classic Neg. is the weakest. Acros has no built-in grain.
- **NOISE REDUCTION Off**, one step below -2.
- **Halation** and **Grain**: Off, Weak or Strong. Both work in RAW CONVERSION and on normal JPEG photos in P, S, A and M, also with a manual lens on an adapter without contacts.

### Recipes
- 15 built-in recipes, up to 64 on the card.
- A recipe can set film simulation, Grain, Halation, dynamic range, ISO, white balance with shift, color temperature, color, sharpness, highlight tone, shadow tone and noise reduction.
- Create, edit, rename, copy and delete recipes on the camera.
- "Keep" leaves a setting as it is on the camera.
- Open them from the shooting menu, the Q menu, the page Extra or the Fn button.
- A backup copy of your recipes is kept on the card.
- CUSTOM 1-7 no longer shows in the menu, but it is not erased. It is back when you start without the card.

### Image sizes
- **L 4:3** (4352 x 3264).
- **L XPan**, 65:24 (4896 x 1808).
- For JPEG. A RAF always keeps the full frame.
- **4:3 preview**: the live view fills the whole LCD at every image size, with lines or arrows that show where the photo ends.

### Manual focus and manual lenses
- **Red focus peaking** on the LCD and in the electronic viewfinder, with a choice of color (White, Red) and strength (Low, High).
- **Optical viewfinder**: hold the command dial to see the magnifier for as long as you hold it. A contrast bar under the AF frame turns green when you are back at the sharpest point.
- **Lens corrections without contacts**: distortion, color shading and peripheral illumination also work at Lens 5 and Lens 6 with an adapter without contacts.

### Controls
- **Exposure compensation in M with AUTO ISO**: the dial shifts only the ISO.
- **MACRO button as an extra Fn button**, with 16 choices.

### Screen and menus
- Thin, dark menu style in all 35 menu languages.
- New icons in the menus, Q menu, playback, shooting displays and viewfinders.
- New look for the STANDARD display.
- New CUSTOM shooting display with histogram, on the LCD and in the electronic viewfinder. You choose what it shows in DISP. CUSTOM SETTING.
- New menu page **Extra** for everything this firmware adds.

### Safety
- Checks for firmware 3.82 at start. With any other version it changes nothing.
- Checks its own files. If the style file is missing or damaged, you get the normal Fujifilm menus.
- FORMAT in the camera keeps this firmware, your recipes and settings on the card (cards of 4 to 32 GB).
- Fix for a timing bug that can freeze firmware 3.82 on a half press in the emulator. Not yet confirmed on a real camera. With a screen on the HDMI output we could not trigger it in normal use; the fix covers that case too, as a precaution.

## New in 4.5 (since 4.4)
- Six more film simulations, as approximations.
- NOISE REDUCTION Off.
- Red focus peaking, with color and strength on the page Extra.
- Magnifier while you hold the dial, and a contrast bar, in the optical viewfinder.
- 4:3 preview on the LCD.
- Exposure compensation in M with AUTO ISO.
- MACRO button as an extra Fn button. The macro strip now opens when you **release** the button.
- Lens corrections at Lens 5 and 6 without contacts.
- FORMAT keeps the firmware on the card.
- Fixed: with L 4:3 and the focus switch on M, the AF frame on the LCD was too high.

## Known limitations
- X-Pro 1 with firmware 3.82 only.
- Real speed, colours, autofocus and card behaviour have not been measured on a camera yet.
- With Halation or Grain, a photo takes several seconds longer to save. Take the card out too early and you lose that photo.
- Effects on photos do not work for RAW only, continuous shooting, bracketing, multiple exposure, panorama or movies.
- 4:3 and XPan exist in size L only. With RAW only, photos stay 3:2.
- FORMAT keeps this firmware only if the camera says "Erases photos, keeps mod". Whether a real camera starts from a card restored this way is not known yet. If the power fails during FORMAT, copy the files again on a computer.
- `ffboot.bin` and `SHOTPRO/STIJL.BIN` belong together. Always replace both.
- Red peaking could flicker in bright light: we do not know the real speed. White is the original peaking. Movies and HDMI always use white, and there is no peaking inside the optical viewfinder.
- With exposure compensation in M with AUTO ISO, the scale shows your correction and no longer the meter reading.
- How the new films and NOISE REDUCTION Off look in a real photo is not known yet. EXIF says -2 for Off.
- The page Extra is in English in every menu language.
- One more speed-up, faster filling and copying of memory (`SNEL_GEHEUGEN` in the source), stays **switched off by default** in 4.5. The tests with it switched on were not finished.

## Testing
1. Check that a photo from your camera says **Ver3.82** in its EXIF data. Any other version: stop.
2. Run the test cards in order: start marker, read test, backup, memory test.
3. Only then start 4.5.
4. Report what you saw: camera, lens or adapter, card size, what you pressed, and a photo of the screen.

Emulator tests of this release: emulator only, never a real camera. There was **no complete round on this exact card**. Our regular list has 355 test groups, and they were divided like this:

- **281 groups**, our selection for the last step of the work: 158 passed on the build just before this release (67 of them in a last short run), and 123 passed only on the build before that one.
- **The other 74 groups**, run on the build just before this release: 71 passed and 3 did not:
  - `evm-scherm`: 189 of 190 comparisons were equal. In one, the left edge of the bright frame in the optical finder was 2 pixels off. That frame follows the focus distance, and on the normal firmware it also shifts by a few pixels between shots. We did not run this test again.
  - `streepjes`: a real drawing fault: thin lines in the names of the new film simulations. It is fixed in the change described below, and the same test then passed on the released card (2769 checks, 0 wrong).
  - `streepjes-scherm`: 237 of 243 checks passed. The six others were a mistake in the test itself: the camera stores Noise Reduction Off as -2 as well, and the test mixed the two up. With the test corrected, all 243 checks passed on the released card.

After those runs we made one more change: The names of the six new film simulations are now drawn without thin lines (18 small images of text); nothing else on the card changed except the checksums and packing that follow from it. On this exact card 11 test groups ran: 10 passed, 1 did not:

  - `streepjes-scherm`: 237 of 243 checks passed. The six others were a mistake in the test itself: the camera stores Noise Reduction Off as -2 as well, and the test mixed the two up. With the test corrected, all 243 checks passed on the released card.

The other results above were not repeated on it.

Five extra long tests of the half-press freeze are not in that list and were not repeated on these builds.

SHA-256 of the finished card, for comparison with your own build:

```
59a8e105acb6ac6d49aea0317fbfcd5bd3ca58d12b153d2f1e3b85daaa4353fe  ffboot.bin
7661dadc8211ccaaacf2d2de86c612ae8a1e396a784733abe81887785cb19c88  ffsys.bin
61b42d89c2903305cf53a94f1e2a492045026520893b8527b4e48087edd8ced1  SHOTPRO/STIJL.BIN
dddc9cf0160c797b413aca04135c408a5fdd841c0c3c659e85aad316bf2989de  SHOTPRO/RECEPTEN.BIN
7d6f4d2fb29d01653798a454fc5fd96a94622d930b7a5a072fb7e78fd490497c  SHOTPRO/RECIPES.TXT
```

No Fujifilm firmware is included. You build the card from your own official FPUPDATE.DAT 3.82, and you may not share the finished card.

---

## What is not in this repository

- **No finished card and no firmware.** You build the cards on your own computer from your own copy of the official update file `FPUPDATE.DAT` for the X-Pro 1, version 3.82, from Fujifilm (38,274,200 bytes, SHA-256 `709e26f6dd77e922660010628fb20937b269be871b188b8810eb2cb4d5d33236`). The build checks this file and stops at anything else.
- **No code from [rjcalow's project](https://github.com/rjcalow/Fujifilm-xpro1-CC-patch)**, although every card needs it: it holds the start-up from the SD card and the Classic Chrome values. It has no licence, so nothing of it is copied here. The build reads it from your own download. See [ORIGIN.md](ORIGIN.md).
- The emulator and the tests are not included.

Everything in the folder `build/` contains firmware by Fujifilm. **Do not share it, and do not share a finished card.**

## Building the cards

You need a Linux computer with Python 3.10 or newer, git and 7-Zip (the command `7z`; on Debian and Ubuntu: `sudo apt install 7zip git python3-venv`). You do **not** need Rust if you use the zip file of the release. Windows (with WSL) and macOS have not been tried. Use a folder without spaces in its path. About 1 GB of disk space.

1. Download `ShortShotPro1-4.5.zip` from the release, not "Source code", and unpack it.
2. In that folder:

```sh
python3 -m venv venv
venv/bin/pip install -r requirements.txt

git clone -c core.autocrlf=false https://github.com/rjcalow/Fujifilm-xpro1-CC-patch rjcalow
git -C rjcalow checkout db4dec14369eb32772311e0df8b06d079bfdf745

./build.sh --firmware /path/to/FPUPDATE.DAT --rjcalow rjcalow --python venv/bin/python
```

3. Look at the last lines. Every card must say **IDENTICAL to the tested card**. The result is in `build/cards`:

| Folder | Card |
|---|---|
| `1-start-marker` | only shows that starting from the card works |
| `2-read-test` | lets a computer read the camera over USB, nothing else |
| `3-backup` | copies the internal memory of the camera to the SD card |
| `4-memory-test` | checks that the memory we use is really free |
| `ShortShotPro1` | the firmware itself |

- **SAME CODE as the tested card**: also good. Your 7-Zip is another version and packed the file a little differently.
- **NOT the tested card**: do not use it. Report it.

"Tested card" means the card we made and ran in the emulator. It does not mean that every test ran on it: see "Emulator tests of this release" above.

Then read [MANUAL.md](MANUAL.md), from the beginning.

SHA-256 of the test cards:

```
e7af6d5a2e4bef1bd7ad4fb018a650a8b87521edd40624ddeba7cfac660ec8c4  1-start-marker/ffboot.bin
79118fee084ce0abf5561a99a48d2709898c9272a2d66a80bde07f790b6fab6f  2-read-test/ffboot.bin
cebd12f36eb9f3e89511e8b9c875e84a252ad5ef9a306016a117edbe6cfee092  3-backup/ffboot.bin
2ef82ddcfd5321e6dfbf01a07b97618621da6d93c725e539225100856f9320c3  4-memory-test/ffboot.bin
```

### Compiling everything yourself

The folder `prebuilt/` in the zip file holds the compiled form of our own Rust code. Pieces of 8 bytes or more that also occur in Fujifilm's firmware were cut out; the build puts them back from your own `FPUPDATE.DAT` and checks the result. To compile it yourself instead, install [Rust](https://rustup.rs) and add `--from-source`:

```sh
rustup toolchain install nightly-2026-10-10 --profile minimal --target armv7r-none-eabi
./build.sh --firmware /path/to/FPUPDATE.DAT --rjcalow rjcalow --python venv/bin/python --from-source
```

This gives the same cards, byte for byte.

### Options

- `--recipes FILE`: your own recipes instead of `bron/RECIPES.TXT`. The result can then not be compared with the tested card.
- `--variant v4rand`: 4:3 with black borders on the display, for if 4:3 does not look right. Tested less.
- `--only testcards` or `--only ShortShotPro1`.

The source has more switches, such as `SNEL_GEHEUGEN` (faster filling and copying of memory, **off by default** in 4.5). `build.sh` ignores them if you set them yourself, so that everybody gets the tested card.

## Folders

Comments and most names in the code are in Dutch.

| Folder | Contents |
|---|---|
| `crate/`, `bv/`, `ef/`, `foto/`, `formaat/`, `gedeeld/` | code that runs on the camera (Rust): recipes, extra films and the MACRO button; image sizes and 4:3 preview; Halation and Grain; effects on photos and peaking; FORMAT; shared parts |
| `stijl/` | menu style: code, letters, icons and the scripts that turn them into one file |
| `bron/`, `py/` | the recipes and the program that converts them |
| `onze/` | puts everything on one card, on top of rjcalow's project |
| `testcards/` | the backup card and the memory test, and the programs for the computer |
| `tools/` | reads your firmware file, checks the result |

## Licence

GPL-2.0-only; see [LICENSE](LICENSE). Exceptions, among them the letters (SIL Open Font License 1.1): [LICENSE-NOTES.md](LICENSE-NOTES.md). Credits: [CREDITS.md](CREDITS.md).

Fujifilm, X-Pro1, Classic Chrome, PROVIA, Velvia, ASTIA and other names are trademarks of FUJIFILM Corporation; XPan is a name used by Hasselblad. This project is not affiliated with or endorsed by either.
