# Manual

**Read the warning in [README.md](README.md) first: this is barely tested on real cameras.** One tester reports that an earlier preview build of 4.4 starts and takes normal photos. This release, 4.6, has not run on a real camera yet. Everything new in 4.5 and 4.6 has only been tried in an emulator (see "Testing" in the README).

The order is: prepare, four test cards, and only then ShortShotPro1. **Stop at every result that is not in the tables below**, and report it.

## Never do this

- Never put `FPUPDATE.DAT` on a card, and never switch on with **DISP/BACK** held down. That is Fujifilm's update mode.
- If the camera ever mentions an update: do not confirm, switch off, take the battery out.
- Never use a card or file from somebody else.
- Do not format test cards 1 to 4 in the camera: that removes the start files. For ShortShotPro1 itself, see "Formatting the card" below.
- Never mix `ffboot.bin` and `STIJL.BIN` of two versions. Always replace both.
- Do not take the card out while the camera is on.

## Preparing

1. **Check the firmware.** Take a JPG with the normal camera and run `python3 tools/photo_version.py PHOTO.JPG` on the original file. It must say **Ver3.82**. Any other version: stop. These cards do not fit.
2. Photograph every page of the menu, and CUSTOM 1 to 7, with your phone.
3. Set QUICK START MODE to ON, POWER SAVE MODE to OFF, AUTO POWER OFF to OFF and FILM SIMULATION to PROVIA.
4. Have a full battery ready, and SD cards of **at most 32 GB** without photos you need.

## Making a card

1. Format the SD card on a computer as **FAT32** (not exFAT).
2. Copy the **contents** of one folder from `build/cards` to the top level of the card: `ffboot.bin`, `ffsys.bin` and, if there is one, the folder next to them.
3. Eject the card, take it out and put it back in. Otherwise you check the computer's memory instead of the card.
4. Check the copy: `python3 tools/verify.py --card /path/to/card 1-start-marker` (use the name of the folder you copied). It must say IDENTICAL or SAME CODE. A damaged copy can still start halfway, so do not skip this.

The folder on test card 4 is called `FUJIMOD`, the one of ShortShotPro1 is called `SHOTPRO`. That is how it should be: the test cards are older.

## Starting from a card

1. Camera off. Take the battery out, wait ten seconds, put it back.
2. Insert the card.
3. Hold **Fn** and at the same time press the **command dial** on the back (press it like a button, do not turn it).
4. Switch the camera on and keep holding both for five seconds.
5. Wait thirty seconds. **Do not touch the shutter button.** A green light that flickers is normal.

Do this from step 1 for every other card: without taking the battery out, the previous card stays in the camera's memory.

**Black screen?** Wait a full minute. Still black: battery out, card out, wait ten seconds, battery in, switch on normally. The camera then starts as always. Three times black with the same card: stop and report it.

**The proof is in the photo.** After every start, take a photo and run `photo_version.py` on it. Ver3.89 means one of our cards was running, Ver3.82 is the normal firmware. (The number 3.89 is only a marker.)

## Test card 1: start marker

Changes nothing except the version number in photos. Start from the card and take a photo.

| The photo says | Then |
|---|---|
| Ver3.89 | it works, go on |
| Ver3.82 | the card was not used. Try twice more: battery out, and really press the dial. Then try another SD card |
| no photo, black screen | see "Black screen" above |

Now switch off, wait a minute, switch on without holding any button and take another photo. Both answers are fine: Ver3.89 means the start survives switching off for a short time, Ver3.82 means you start with Fn and the dial every time. Write down which one it was.

## Test card 2: read test (USB)

This card lets a computer read the camera's memory over USB. It cannot write. If you have no Linux computer with a USB cable for the camera, skip this card and say so in your report.

1. `venv/bin/pip install pyusb`
2. Linux only lets you use the camera after this (once; then plug in again):
   ```sh
   echo 'SUBSYSTEM=="usb", ATTR{idVendor}=="04cb", ATTR{idProduct}=="0280", TAG+="uaccess"' | sudo tee /etc/udev/rules.d/70-xpro1.rules
   sudo udevadm control --reload
   ```
3. Start from the card. Only then plug in the cable. The camera's menu does not respond while it is connected.
4. `venv/bin/python testcards/read/read_usb.py what`, then `venv/bin/python testcards/read/read_usb.py backup my-camera`

| The program says | Then |
|---|---|
| RESULT: BACKUP OK | unplug, go on |
| RESULT: NORMAL FIRMWARE | the card did not start: start again |
| RESULT: FAILED, UNKNOWN or NOT OK | cable out, battery out, report it. Do not go on |

Keep the folder `my-camera` in two places. It belongs to your camera: do not share it.

## Test card 3: backup

Copies the whole internal memory of the camera to the SD card (136 MB). It only reads the camera. There is no program to put the copy back; it is there so that we know exactly what was in your camera.

1. Empty SD card of 4 to 32 GB, full battery, lens on the camera, AUTO POWER OFF on OFF.
2. Start from the card. Stay in the shooting display and touch nothing. No text after half a minute, or no lens with contacts? Press DISP/BACK once.
3. You see `BACKUP WAIT`, then `BACKUP 1%` to 100%, then `CHECK 1%` to 100%. We expect 3 to 10 minutes; nobody has measured it on a camera.

| The display says | Then |
|---|---|
| `BACKUP OK` | switch off, card into the computer. `BAD` or `DIFF` with a number behind it is not dangerous: report it |
| `BACKUP STOP CARD FULL` or `CARD WRITE` | battery out, another SD card, again |
| `BACKUP STOP` and another word | photo of the display, battery out, report it |
| the number does not change for two minutes | battery out, try once more. The same again: stop and report it |

4. `python3 testcards/backup/check_backup.py /path/to/card/XP1BACK --update /path/to/FPUPDATE.DAT`

**Only go on when it says COPY OK.** Keep the folder `XP1BACK` in two places and send it to nobody: it contains the serial numbers of your camera and lenses.

## Test card 4: memory test

Fills the memory that ShortShotPro1 wants to use with a pattern, and keeps checking that the camera leaves it alone.

1. Copy the folder `FUJIMOD` too. Lens on the camera. Start from the card.
2. The shooting display shows `MEM WAIT`, and after about ten seconds `MEM OK 0m`. No text: press DISP/BACK, or look at the display on the back instead of the viewfinder.
3. Use the camera for twenty minutes without switching it off: some photos in JPG and RAW, a burst until it slows down, a panorama, a one-minute movie, look at photos and zoom in, convert a RAW (playback, MENU, RAW CONVERSION), all menus and the Q menu.
4. Go back to the shooting display and leave the camera alone for half a minute. Read the line and photograph it with your phone.

| The display says | Then |
|---|---|
| `MEM OK 15m` or a higher number | good, go on |
| `MEM OK` with a lower number | use the camera a bit longer, look again |
| `MEM BAD` and eight characters | stop. Not harmful to the camera, but ShortShotPro1 must not be used. Report the eight characters |
| still `MEM WAIT` after a minute | stop and report it |

5. Send the files `MEM001.TXT`, `MEM002.TXT` and so on from the folder `FUJIMOD` with your report. They contain only memory addresses and times.

## ShortShotPro1

Only after the four test cards. Copy the contents of `build/cards/ShortShotPro1`: `ffboot.bin`, `ffsys.bin` and the folder `SHOTPRO`. Start from the card as above. It works if the menu has a page **Extra** (tab with three sliders). In 4.6 that page has seven lines: Halation, Grain, Effects on photos, Peaking, View in black & white, 4:3 preview and Recipes.

**Coming from 4.4 or 4.5?** The test cards are the same, and card 4 covers all the memory that 4.6 uses: if all four were good, you need not repeat them. Copy your own `SHOTPRO/RECEPTEN.BIN` to the computer first, and `EFFECT.BIN` and `FNKNOP.BIN` too if you want to keep your choices on the page Extra and for the MACRO button. Then replace **both** `ffboot.bin` and `STIJL.BIN`, put your own files back, and take the battery out for ten seconds before you start. If you see View in black & white on the page Extra, 4.6 is running.

### Recipes

- **Choose:** MENU/OK, Extra, Recipes. Or Recipes in the shooting menu. Or Q: turn the command dial on the first field. Off = your own settings.
- **Shortcut:** hold Fn (or MENU, FUNCTION (Fn) SETTING) and choose Recipes. After that, a short press on Fn opens the list. Without the card that choice is called SELECT CUSTOM SETTING again.
- **Edit:** go to a recipe and press right. Or Edit recipes in the shooting menu, or hold Q for three seconds; there OK opens the sheet too. Right opens the choices of a line. Keep = whatever the camera itself is set to. BACK asks "Save recipe", with Cancel selected: choose OK. Only then is it saved.
- **Make a new recipe, step by step:**
  1. MENU/OK, page Extra, Recipes, MENU/OK. (Or Edit recipes in the shooting menu.)
  2. Go to **New recipe**, the second line, right below Off. Press MENU/OK.
  3. You see a sheet called "My recipe 1" with the current settings of the camera. Go to a line, press right, choose a value, press MENU/OK.
  4. Press DISP/BACK. The camera asks "Save recipe", with **Cancel** selected. Press up to select OK, then MENU/OK. Only now is it saved.
  5. You are back in the list, on your new recipe. MENU/OK uses it.
- New recipe is not in the Q menu. The list holds 64 recipes; when it is full it says "List full (64)" and New recipe is gone until you delete one. Copy recipe and Delete recipe are at the bottom of the sheet.
- **Rename:** up and down choose the letter, left and right move, OK is done. At most 20 letters.
- "Not saved on card": your change lasts until you switch off.
- The list is in `SHOTPRO/RECEPTEN.BIN`, a copy in `RECEPTEN.BAK`. If the first is damaged, the camera uses the copy; without both, the 15 built-in recipes.
- The supplied recipes are test settings, not finished looks. To make a list on the computer, edit `RECIPES.TXT` (the rules are at the top) and run `python3 py/recept.py maak RECIPES.TXT RECEPTEN.BIN`. Putting that file on the card replaces what you changed on the camera. The camera does not read the text file.

### Film simulations

Six more, at the bottom of FILM SIMULATION: **Classic Neg., Nostalgic Neg., Eterna, Bleach Bypass, Reala Ace** and **Acros** (also +Ye, +R, +G). Also in the Q menu, FILM SIMULATION BKT, RAW CONVERSION and recipes (`film = classic neg`). Some lists use short names.

- They are approximations based on measurements, not copies of Fujifilm's. Classic Neg. differs most. Acros has no built-in grain; you can add Grain on the page Extra.
- Without the card the camera is on PROVIA or, for Acros, on MONOCHROME with the same filter.
- Not known yet: how they look in a real photo. First test: tripod, daylight, RAW+JPEG, PROVIA and then each film of the same subject.

### NOISE REDUCTION Off

The sixth line of NOISE REDUCTION, below -2. In the Q menu: one click past -2. In recipes: `noise reduction = off`. Not in Movie and Panorama. EXIF says -2. A RAF taken with Off is converted with Off as long as NOISE REDUCTION in RAW CONVERSION stays at -2. Not known yet: how the noise looks. Compare -2 and Off at ISO 6400, 1600 and 200.

### Manual focus

- **Red peaking:** focus switch on M, MF ASSIST on FOCUS PEAK HIGHLIGHT. On the page Extra, choose **Peaking**: White low, White high, Red low or Red high (starts as Red high). It works on the LCD and in the electronic viewfinder, disappears on a half press and never ends up in the photo. Movies and HDMI keep the white peaking. If red flickers in bright light, choose White and report it. With a lot of noise, high can mark parts that are not sharp: use low.
- **Magnifier in the optical viewfinder:** hold the command dial. The electronic viewfinder shows the magnifier until you let go. A short press leaves it on, as before. A half press always takes you back. Holding the dial no longer switches MF ASSIST in the optical viewfinder.
- **Contrast bar in the optical viewfinder:** with MF ASSIST on FOCUS PEAK HIGHLIGHT, a bar appears under the AF frame. Turn past the sharpest point and back: green means you are there again. The first time it stays white, because the camera does not know the highest point yet. A half press starts over. MF ASSIST on STANDARD: no bar. Treat it as a hint; the magnifier is the real check.

### Lenses without contacts

Set SHOOT WITHOUT LENS to ON. In MOUNT ADAPTOR SETTING, **Lens 5** and **Lens 6** now also offer Distortion correction, Color shading correction and Peripheral illumination correction, each lens with its own values. Lens 1 to 4 are as before. Not known yet: how strong each step is in a real photo. A metal adapter that touches the contacts may be seen differently; then the lines stay grey.

### Exposure compensation in M with AUTO ISO

Fixed shutter speed, fixed aperture, ISO on one of the AUTO settings: the exposure compensation dial now shifts only the ISO, 1/3 stop per click. The scale shows your correction instead of the meter reading, so it does not warn you when the ISO is already at its limit. With a fixed ISO, and in B, nothing changes. Not known yet: the real exposure.

### MACRO button

Hold it for a second and a half for a list of 16 choices, including Recipes. Or use the third line of FUNCTION (Fn) SETTING. After that, a short press does what you chose; it starts as MACRO. The macro strip now opens when you release the button. The choice is stored in `SHOTPRO/FNKNOP.BIN`, with a copy in `FNKNOP.BAK`.

### View in black & white

Page Extra, **View in black & white** (Off, On; starts as Off). The live view is black and white on the LCD and in the electronic viewfinder, with every film simulation and recipe. The photo, the RAF, the image after the shot and playback stay in color. Only the color goes away: brightness and contrast are those of the film you chose. Red peaking stays red. Not in Movie and Panorama, and nothing changes in the optical viewfinder. Not known yet: how it looks on a real camera. First test: Velvia, On, RAW+JPEG. The live view should be gray, the image after the shot and playback in color.

### 4:3 preview

Page Extra, **4:3 preview** (Off, On; starts as Off). The live view fills the whole LCD. With 3:2, arrows show that the photo continues left and right; with 16:9, 1:1 and XPan, lines show where it ends. The photo itself does not change. Not in the viewfinders, movies, panorama or multiple exposure. First check that L 4:3 looks right with this option Off: both use the same display size.

### Formatting the card

On a card of 4 to 32 GB, FORMAT can keep ShortShotPro1. Read the second line of the question:

| The display says | OK does |
|---|---|
| Erases photos, keeps mod | erases the photos; the firmware, recipes and settings stay |
| Cannot keep mod: all erased | erases everything. Choose Cancel and copy the folder `SHOTPRO` to a computer first |
| Erase all data | erases everything: no ShortShotPro1 on this card, or `STIJL.BIN` was not loaded |

Other files on the card are always erased. Do not switch off or take the card out until the FORMAT screen is gone. If the power fails, the normal firmware starts and you copy the files again on a computer. Not known yet: whether a real camera starts from a card restored this way. Try it first with a card without important photos.

### Halation and Grain

- Set them on the page Extra: Off, Weak or Strong.
- **RAW CONVERSION** (playback, photo with RAW, MENU/OK): always uses the page Extra. Q creates, OK saves.
- **Normal photos:** also set Effects on photos to On (it starts as Off). Then every single photo with a JPEG gets them. Not in continuous shooting, bracketing, multiple exposure, panorama, movies or RAW only.
- If the chosen recipe has its own Halation or Grain, that wins, also only with Effects on photos on On. The RAF itself never changes.
- Saving takes longer. You can go on taking photos; PLAY does nothing for a moment and switching between display and viewfinder waits until the work is done. **Wait before you take the card out or switch off.**

### Image sizes

IMAGE SIZE has two more lines, **L 4:3** and **L XPan**. A RAF always keeps the full frame. With RAW only, everything stays 3:2. With XPan the two outermost rows of AF points lie outside the photo.

### Shooting display

Press DISP/BACK until you see CUSTOM. Choose what it shows in DISP. CUSTOM SETTING.

## Back to normal

1. Set FILM SIMULATION to a normal one first (for example PROVIA): the normal firmware does not know Classic Chrome. If you forget it with one of the six new films, the camera is on PROVIA or MONOCHROME by itself. Set Recipes to Off.
2. Switch off, take the battery and the card out, wait ten seconds, put the battery in, switch on.
3. Take a photo: it says Ver3.82 again. Ver3.89: the battery was out too briefly, wait a minute.

ShortShotPro1 writes nothing to the camera's permanent memory. The camera itself saves its settings there when you switch off, as always, and that includes settings you changed while the card was running.

## If something goes wrong

- Normal Fujifilm menus instead of the thin ones, and no Halation, Grain or extra films: `STIJL.BIN` is missing, damaged or from another build. `ffboot.bin` and `STIJL.BIN` belong together.
- A damaged card can make the start take half a minute longer.
- The camera hangs and does not switch off: battery out, wait ten seconds, start again. The normal firmware 3.82 can very rarely freeze on a half press; ShortShotPro1 repairs that. We found it in the code and in the emulator and do not know whether a real camera does it. With a screen on the HDMI output we could not trigger it in normal use; the repair covers that too, as a precaution. Write down when it happened.
- PROTECTED CARD: the lock on the SD card is on.
- Card error after FORMAT: the card did not return what was written to it. Format once more without switching off, or use another card.
- The normal firmware starts after FORMAT: copy the files again on the computer.

## What to report

Which card and which step, camera firmware, lens or adapter (with or without contacts), brand and size of the SD card, what you pressed, what you saw, and a photo of the display. For photos: the original file. **Never send** the folders `XP1BACK`, `my-camera` or `build`.
