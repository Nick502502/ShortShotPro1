# Manual

**Read the warnings in [README.md](README.md) first.** wild-13 has only been tested in an emulator. An earlier build, wild-12, started on one real X-Pro 1, but PLAY often did not respond, and the viewfinder curtain got stuck and the battery ran empty; that cause is unknown.

**Stop at every result that is not described here**, and report it.

## Never do this

- **Never flash it.** This version runs from the SD card only.
- **Never put `FPUPDATE.DAT` on this card.** The build needs that file on your computer; it does not belong on a card.
- **Never switch on with DISP/BACK held down** while there is an `FPUPDATE.DAT` on a card. That is Fujifilm's update mode. You do not need those buttons to see the version: read it from a photo, as described below.
- If the camera ever mentions an update: do not confirm, switch off, take the battery out.
- Never use a card or file from somebody else, and never share your own.
- Never mix `ffboot.bin` and `WILD.BIN` of two builds. Always replace both.
- Do not take the card out while the camera is on.

## Battery

- Use a **full battery**, preferably a newer one.
- **Take it out of the camera when you are done**, also when the camera is switched off. Do not leave it in until next time.
- If the battery drains faster than normal, or the viewfinder curtain hangs halfway: camera off, battery out, card out. Write down what you did just before and report it.

## Preparing

1. **Check the firmware.** Take a JPG with the normal camera and run `python3 tools/photo_version.py PHOTO.JPG` on the original file. It must say **Ver3.82**. Any other version: stop.
2. If you never used one of our cards on this camera, first do the four test cards of release v4.6, in order. They show that starting from the card works, make a backup, and test the memory.
3. Photograph every page of the menu, and CUSTOM 1 to 7, with your phone.
4. Set QUICK START MODE to ON, POWER SAVE MODE to OFF, AUTO POWER OFF to OFF and FILM SIMULATION to PROVIA.

## Making the card

1. Use an SD card of **16 or 32 GB** without photos you need. Format it on a computer as **FAT32** (not exFAT).
2. Copy the **contents** of `build/card` to the top level of the card: `ffboot.bin`, `ffsys.bin` and the folder `SHOTPRO`. Nothing else.
3. Eject the card, take it out and put it back in. Otherwise you check the computer's memory instead of the card.
4. Check the copy: `python3 tools/check_card.py build/card /path/to/card`. It must say **THE CARD IS GOOD**.

**Coming from 4.6?** Use another card, or copy your own `SHOTPRO/RECEPTEN.BIN` to the computer first and put it back afterwards. `check_card.py` then says that this file is different; that is fine.

## Starting

1. Camera off. Take the battery out, wait ten seconds. Insert the card. Put the battery in.
2. Hold **Fn** and at the same time press the **command dial** on the back (press it like a button, do not turn it).
3. Switch the camera on and keep holding both until the green light burns or flickers.

| You see | It means |
|---|---|
| Green flickers, then the shooting screen | 5.0.wild is running. The menu has a page **Extra** (tab with three sliders) |
| Orange for a second or two, then the normal camera; the menu says WILD NOT READ at the top | `SHOTPRO/WILD.BIN` is missing or damaged. Normal 3.82 is running. Copy the card again |
| No light | The camera did not read the card. It starts normally or stays dark: battery out, wait ten seconds, and once more |

**Black for a full minute?** Battery out, card out, wait ten seconds, battery in, switch on normally. Three times black: stop and report it.

**Which version is running?** Take a photo and run `photo_version.py` on it. Ver3.89 means one of our cards was running, Ver3.82 is the normal firmware. (The number 3.89 is only a marker, the same one as in 4.6.)

**Off and on again:** in the emulator 5.0.wild keeps running when you use the switch. On a camera we do not know. If you see the normal menus, start again with Fn and the command dial.

## Using it

The menu is in English only.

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

Hold it for a second and a half for a list of choices, including Recipes and FOCUS CHECK. Or use the third line of FUNCTION (Fn) SETTING. After that, a short press does what you chose; it starts as MACRO. The macro strip now opens when you release the button. The choice is stored in `SHOTPRO/FNKNOP.BIN`, with a copy in `FNKNOP.BAK`.

### FOCUS CHECK on a button

Hold Fn, down or MACRO for a second and a half and choose FOCUS CHECK. Set the focus switch on the front to **M**. A press of the button turns the magnifier on and off; turn the command dial to switch between 3x and 10x. With autofocus the button does nothing. In normal 3.82 that button then does what it did from the factory.

### PLAY

If you press PLAY right after a photo, or while Halation or Grain is being computed, the camera remembers it and opens playback as soon as it can. Another button, or 30 seconds, cancels it. If PLAY does not respond on your camera, please write down: how long after the last photo, with or without Halation or Grain, whether MENU still worked, and whether it also happens without the card.

### View in black & white

Page Extra, **View in black & white** (Off, On; starts as Off). The live view is black and white on the LCD and in the electronic viewfinder, with every film simulation and recipe. The photo, the RAF, the image after the shot and playback stay in color. Only the color goes away: brightness and contrast are those of the film you chose. Red peaking stays red. Not in Movie and Panorama, and nothing changes in the optical viewfinder. Not known yet: how it looks on a real camera. First test: Velvia, On, RAW+JPEG. The live view should be gray, the image after the shot and playback in color.

### 4:3 preview

Page Extra, **4:3 preview** (Off, On; starts as Off). The live view fills the whole LCD. With 3:2, the photo continues left and right of what you see (4.6 showed arrows for that; they are gone); with 16:9, 1:1 and XPan, lines show where it ends. The photo itself does not change. Not in the viewfinders, movies, panorama or multiple exposure. First check that L 4:3 looks right with this option Off: both use the same display size.

### Formatting the card

On a card of 4 to 32 GB, FORMAT can keep ShortShotPro1. Read the second line of the question:

| The display says | OK does |
|---|---|
| Erases photos, keeps mod | erases the photos; the firmware, recipes and settings stay |
| Cannot keep mod: all erased | erases everything. Choose Cancel and copy the folder `SHOTPRO` to a computer first |
| Erase all data | erases everything: no ShortShotPro1 on this card, or `WILD.BIN` was not loaded |

Other files on the card are always erased. Do not switch off or take the card out until the FORMAT screen is gone. If the power fails, the normal firmware starts and you copy the files again on a computer. Not known yet: whether a real camera starts from a card restored this way. Try it first with a card without important photos.

### Halation and Grain

- Set them on the page Extra: Off, Weak or Strong.
- **RAW CONVERSION** (playback, photo with RAW, MENU/OK): always uses the page Extra. Q creates, OK saves.
- **Normal photos:** also set Effects on photos to On (it starts as Off). Then every single photo with a JPEG gets them. Not in continuous shooting, bracketing, multiple exposure, panorama, movies or RAW only.
- If the chosen recipe has its own Halation or Grain, that wins, also only with Effects on photos on On. The RAF itself never changes.
- Saving takes longer. You can go on taking photos; a press of PLAY is remembered and opens playback when the work is done, and switching between display and viewfinder waits until the work is done. **Wait before you take the card out or switch off.**

### Image sizes

IMAGE SIZE has two more lines, **L 4:3** and **L XPan**. A RAF always keeps the full frame. With RAW only, everything stays 3:2. With XPan the two outermost rows of AF points lie outside the photo.

### Shooting display

Press DISP/BACK until you see CUSTOM. Choose what it shows in DISP. CUSTOM SETTING.

## Back to normal

1. Set FILM SIMULATION to a normal one first (for example PROVIA), and Recipes to Off.
2. Switch off, take the battery and the card out, wait ten seconds, put the battery in, switch on.
3. Take a photo: it says Ver3.82 again. Ver3.89: the battery was out too briefly, wait a minute.

5.0.wild does not change the firmware in the camera. The camera itself saves its settings in its memory when you switch off, as always, and that includes settings you changed while the card was running.

## If something goes wrong

- The camera hangs and does not switch off: battery out, wait ten seconds, start again. Write down the screen and the button.
- PROTECTED CARD: the lock on the SD card is on.
- Card error after FORMAT: the card did not return what was written to it. Format once more without switching off, or use another card.
- The normal firmware starts after FORMAT: copy the files again on the computer.

## What to report

Say that it is **5.0.wild-13**. Which step, lens or adapter (with or without contacts), brand and size of the SD card, how old and how full the battery was, what you pressed, what you saw, and a photo of the display. For photos: the original file. **Never send** the folder `build`, the files on the card, or a backup of your camera.
