# Manual

**Read the warnings in [README.md](README.md) first.** This is an experimental test version. wild-15 runs well on one real X-Pro 1, the maintainer's own; the long test round in the emulator is still running. On another camera, with the older wild-12, PLAY often did not respond, and the viewfinder curtain got stuck and the battery ran empty; that cause is unknown.

**Stop at every result that is not described here**, and report it.

## Never do this

- **Never flash it.** This version runs from the SD card only.
- **Never put `FPUPDATE.DAT` on this card.** The build needs that file on your computer; it does not belong on a card.
- **Never switch on with DISP/BACK held down** while there is an `FPUPDATE.DAT` on a card. That is Fujifilm's update mode. You do not need those buttons to see the version: read it from a photo, as described below.
- If the camera ever mentions an update: do not confirm, switch off, take the battery out.
- Never use a card or file from somebody else, and never share your own.
- Never mix files of two builds. Always replace `ffsys.bin`, `ffboot.bin` and `SHOTPRO/WILD.BIN` together.
- Do not take the card out while the camera is on.

## Battery

- Use a **full battery**, preferably a newer one.
- **Take it out of the camera when you are done**, also when the camera is switched off. Do not leave it in until next time.
- If the battery drains faster than normal, or the viewfinder curtain hangs halfway: camera off, battery out, card out. Write down what you did just before and report it.

## Preparing

1. **Check the firmware.** Take a JPG with the normal camera and run `python3 tools/photo_version.py PHOTO.JPG` on the original file. It must say **Ver3.82**. Any other version: stop.
2. If you never used one of our cards on this camera, first do the four test cards, in order. They are only in the zip of [release v4.6](https://github.com/Nick502502/ShortShotPro1/releases/tag/v4.6); that version is deprecated, but its test cards are still the ones to use. They show that starting from the card works, make a backup, and test the memory. Known false alarm: if your camera has a bad memory block inside the firmware area, `check_backup.py` says that many pages differ and "this is not exactly the official 3.82". It does not know that the camera skips such a block. Report it before you go on; one tester had this, and his firmware was the normal 3.82.
3. Photograph every page of the menu, and CUSTOM 1 to 7, with your phone.
4. Set QUICK START MODE to ON, POWER SAVE MODE to OFF, **AUTO POWER OFF to OFF** and FILM SIMULATION to PROVIA. On the maintainer's camera a test card stopped halfway with AUTO POWER OFF on; that may have been the reason.

## Making the card

1. Use an SD card of **16 or 32 GB** without photos you need. Format it on a computer as **FAT32** (not exFAT).
2. Copy the **contents** of `build/card` to the top level of the card: `ffboot.bin`, `ffsys.bin` and the folder `SHOTPRO`. Nothing else.
3. Eject the card, take it out and put it back in. Otherwise you check the computer's memory instead of the card.
4. Check the copy: `python3 tools/check_card.py build/card /path/to/card`. It must say **THE CARD IS GOOD**.

**Coming from an earlier version, 4.x or 5.0.wild?** Your recipes are in `SHOTPRO/RECEPTEN.BIN`. Keep them: copy that file to the computer first and put it back afterwards, or use another card. Replace only `ffsys.bin`, `ffboot.bin` and `SHOTPRO/WILD.BIN`, all three, and do not drag the whole folder `SHOTPRO` over the old one: on a Mac that removes everything that was in it. `check_card.py` then says that `RECEPTEN.BIN` is different; that is fine. If you forget one of the three, the camera starts its normal 3.82. Your display settings of wild-14 stay too; only Focus aid starts at Off again.

## Starting

1. Camera off. Take the battery out, wait ten seconds. Insert the card. Put the battery in.
2. Hold **Fn** and at the same time press the **command dial** on the back (press it like a button, do not turn it).
3. Switch the camera on and keep holding both until the green light burns or flickers. **Then let go of both at once.**

| You see | It means |
|---|---|
| Green flickers, then the shooting screen | 5.0.wild is running. The menu has a page **Extra** (tab with three sliders) |
| Orange for a second or two, then the normal camera; the menu says WILD NOT READ at the top | `SHOTPRO/WILD.BIN` is missing or damaged. Normal 3.82 is running. Copy the card again |
| No light | The camera did not read the card. It starts normally or stays dark: battery out, wait ten seconds, and once more |

**Black for a full minute?** Battery out, card out, wait ten seconds, battery in, switch on normally. Still black? Format the card again on a computer, copy the files again and leave the battery out for a moment: that solved it once on a real camera. Three times black: stop and report it.

**Which version is running?** Take a photo and run `photo_version.py` on it. Ver3.89 means one of our cards was running, Ver3.82 is the normal firmware. (The number 3.89 is only a marker, the same one as in 4.6.)

**Off and on again:** in the emulator 5.0.wild keeps running when you use the switch. We have no exact report from a camera yet. If you see the normal menus, start again with Fn and the command dial.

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
- **Magnifier in the optical viewfinder:** hold the command dial. The electronic viewfinder shows the magnifier until you let go; then the optical viewfinder always comes back. A short press leaves it on, as before. A half press always takes you back. A half press also closes the magnifier when SHOOT WITHOUT LENS is OFF; the camera then still takes no photo, as in normal 3.82, so set it to ON for a lens without contacts. Each look moves the viewfinder curtain twice. If you hear or feel the curtain stick, stop: camera off, battery out. Holding the dial does not switch MF ASSIST in the optical viewfinder.
- **Focus aid, optical viewfinder only:** a small bar under the focus frame. **It starts at Off**: switch it on in DISP. CUSTOM SETTING, Optical finder, Focus aid. It works with every choice of MF ASSIST, and also with lenses without contacts.
  1. Put the focus frame **in the middle**. The camera always measures there in manual focus; with the frame elsewhere there is no bar.
  2. Turn the focus ring slowly. The bar fills up as the contrast rises.
  3. Go past the sharpest point. A line at the right end means that the camera now knows that point.
  4. Turn back until bar and frame are **green**.

  Yellow means that the measurement is too full (very busy or very bright subject): then the bar says nothing. A half press starts over, and so does pointing at something else. **Green is a hint. At wide apertures, always check with the magnifier.** How often green is right has not been measured on a real camera.

### Lenses without contacts

**Frame distance** (DISP. CUSTOM SETTING, Optical finder) chooses the distance for which the bright frame in the optical viewfinder is right. Off also works with a Fujifilm lens; the distances do not, because then the camera moves the frame itself:

| Choice | You see |
|---|---|
| Auto (at the start) | as in normal 3.82: a white frame for infinity and a blue one for 2 m |
| 1 m, 1.5 m, 2 m, 3 m, 5 m, Infinity | one frame, for that distance. The focus frame moves along |
| Off | no bright frames. This also hides the frame for 16:9 and 1:1 |

The frame follows the focal length in MOUNT ADAPTOR SETTING. The brightness of the display in the optical viewfinder now follows the light, also without contacts.

**Set SHOOT WITHOUT LENS to ON.** With OFF, the camera sees no lens and takes no photo. In MOUNT ADAPTOR SETTING, **Lens 5** and **Lens 6** now also offer Distortion correction, Color shading correction and Peripheral illumination correction, each lens with its own values. Lens 1 to 4 are as before. Not known yet: how strong each step is in a real photo. A metal adapter that touches the contacts may be seen differently; then the lines stay grey.

### Shutter speed with the command dial

- In **S and M**, turn the command dial: 1/3 stop per click, in the same range left and right had before. With the shutter speed dial on 1/125 that is 1/80 to 1/200. In P it shifts the program, as left and right did.
- **Press** the dial for the magnifier, as before. If the dial turns one click while you press it, the camera takes that click back. In the optical viewfinder that happens only when the magnifier closes, and not with the focus switch on S or C.
- With a lens that has contacts but no aperture ring, the dial sets the aperture, as in normal 3.82. Use left and right for the shutter speed there: see the next section.

### Left and right as buttons

Left and right are two separate buttons. **Both start at Off and then do nothing on the shooting screen.** In menus and playback they work as always.

- MENU/OK, FUNCTION (Fn) SETTING, **Selector left** and **Selector right**. Or hold left or right for a second and a half on the shooting screen (not when that button is on Shutter speed).
- The choices are those of the MACRO button, plus Off and **Shutter speed**. Shutter speed gives left and right back what they did before: shutter speed in 1/3 stops, or program shift in P.
- In Panorama and Movie they keep the function of the camera.
- With the selector locked (long press on MENU/OK) they do nothing.

### Exposure compensation in M with AUTO ISO

Fixed shutter speed, fixed aperture, ISO on one of the AUTO settings: the exposure compensation dial now shifts only the ISO, 1/3 stop per click. The scale shows your correction instead of the meter reading, so it does not warn you when the ISO is already at its limit. With a fixed ISO, and in B, nothing changes. Not known yet: the real exposure.

### MACRO button

Hold it for a second and a half for a list of choices, including Recipes and FOCUS CHECK. Or use the third line of FUNCTION (Fn) SETTING. Holding it also works while the selector is locked (long press on MENU/OK); that is a known fault. After that, a short press does what you chose; it starts as MACRO. The macro strip now opens when you release the button. The choice is stored in `SHOTPRO/FNKNOP.BIN`, with a copy in `FNKNOP.BAK`.

### FOCUS CHECK on a button

Hold Fn, down, left, right or MACRO for a second and a half and choose FOCUS CHECK. Set the focus switch on the front to **M**. A press of the button turns the magnifier on and off; turn the command dial to switch between 3x and 10x. With autofocus the button does nothing. In normal 3.82 that button then does what it did from the factory.

### PLAY

**Zoom with the command dial:** turn right to zoom in, left to zoom out. From the full photo, left goes to the overviews with small photos. Press the dial to go straight to the focus point, and once more to go back to the full photo. **Browsing is on left and right only**; the dial used to do that too. It takes 20 clicks to zoom in completely.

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

DISP/BACK switches between the views.

**STANDARD** shows one bar at the bottom: on the left the exposure as a number, then shutter speed, aperture, ISO and battery.

- **Shutter speed** is always there, also when the camera chooses it. Without a half press it is an estimate: usually within 1/4 stop, more in very low light or in bright light with an AF lens. The value on a half press is the right one. It can be red in the dark.
- **ISO** on AUTO shows the upper limit you set, for example ISO A3200. A half press shows the ISO the camera picked.
- The number is your exposure compensation. In M with a fixed ISO it is how far the light meter is off; red means two stops or more, two dashes means outside the range of the meter. In B there is no number.
- The letter P/A/S/M, the distance scale and the MF sign are gone from this view. Signs for panorama, movies and multiple exposure stay.
- A battery that is almost empty always shows, in red. The battery stays visible during a half press.

**CUSTOM** can be arranged on the camera.

**The settings:** MENU/OK, fourth tab, DISP. CUSTOM SETTING. First choose the view, then you see only the lines of that view. MENU/OK or right changes a line. DISP/BACK goes one step back. Your choices stay after you switch off and after a cold start. They are stored in the camera with its other settings, not on the card.

**Standard view** (the STANDARD view on the LCD and in both viewfinders)

| Lines | Choices |
|---|---|
| Exposure scale, Electronic level, Battery level | Off, On. At the start: Off, Off, On |
| Text size | Medium, Small, Large: the size of the bar at the bottom. Starts at Medium |

**Custom view** (CUSTOM on the LCD and in the electronic viewfinder)

| Lines | Choices |
|---|---|
| Layout | Full, Info, Quiet. Own means that you changed something |
| Shutter speed, Aperture, ISO, Exposure value, Shooting mode, Metering | Off, On |
| Values place, Values size | Left or Centre, Large or Small |
| Exposure scale | Off, Bottom, Left |
| Film simulation, Image quality, White balance, Dynamic range, Image size, Frames remaining, Battery level | Off, On |
| Frames and battery | Bottom, Top |
| Histogram, Histogram place | Off, Small, Large; one of the four corners |
| Framing guideline, Electronic level, MF scale, AF scale, MF sign, Flash, Drive and macro | Off, On |
| AF frame | On, Half press (only while you half press) |
| Reset custom view | puts this view back to Full. The other two views stay |

**Optical finder** (CUSTOM in the optical viewfinder)

| Lines | Choices |
|---|---|
| Frame distance | see "Lenses without contacts" |
| Focus aid | see "Manual focus" |
| Framing guideline, Electronic level, Histogram, Exposure scale, Metering, Film simulation, White balance, Dynamic range, Frames remaining, Battery level, MF scale, AF scale, Flash | Off, On |
| Shutter, aperture, ISO | Off, On, for the three together |
| Image size and quality | Off, On, for the two together |

In the optical viewfinder, ISO on AUTO shows a small ISO AUTO with the limit next to it. In movies, the camera's own list is used. MF scale is the distance scale; with a lens without contacts it has no pointer.

### Reset

MENU/OK, Set-up, Reset, OK puts back the settings of the camera **and also our own display settings**: all lines of DISP. CUSTOM SETTING above. The page Extra, the image size and the film simulation go back too. The chosen recipe goes to Off; **your list of recipes stays.** Write down your own settings first.

In wild-13 and wild-14 this froze the camera when one of our own film simulations was selected. In wild-15 it does not. If the screen ever stays black after Reset: battery out, wait ten seconds, start again, and report it.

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

Say that it is **5.0.wild-15**. Which step, lens or adapter (with or without contacts), brand and size of the SD card, how old and how full the battery was, what you pressed, what you saw, and a photo of the display. For photos: the original file. **Never send** the folder `build`, the files on the card, or a backup of your camera.
