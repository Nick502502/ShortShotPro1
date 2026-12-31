# Source of the parts that are new in 5.0.wild

To read and to change. The normal build does not compile it: it uses `../parts/`. Comments and most names are in Dutch.

| Folder | Contents | Compiled into |
|---|---|---|
| `menu/` | MENU, Q and 23 menu screens (Rust) | `menu.part` |
| `play/` | playback screens (Rust) | `play.part` |
| `shooting/` | shooting display: STANDARD, CUSTOM and its setting page (Rust) | `shooting.part` |
| `focusaid/` | focus aid, magnifier while the dial is held, distance frame and brightness in the optical viewfinder (Rust) | `focusaid.part` |
| `letters/` | the letters, numbers and battery of the shooting display, from Lato Regular, and the program that puts them in place | `liveletters.part` |
| `startup/` | start from the card: `stub` finds and checks `SHOTPRO/WILD.BIN`, `haak` puts the changes in place while the camera loads (C and ARM assembly) | `startup.part` |
| `playkey/`, `focuscheck/` | remembers a press of PLAY; FOCUS CHECK for Fn, down and MACRO (assembly inside Python) | `playkey.part`, `focuscheck.part` |
| `speed/` | faster division, copying, filling, sorting, histogram (ARM assembly) | `speed.part` |
| `icons/` | drawings of the icons, on top of the drawing tools in `stijl/` | `icons.part`, `icontable.part` |

`menu/`, `shooting/` and `focusaid/` give, compiled with Rust nightly-2026-10-10 for `armv7r-none-eabi`, exactly the bytes of the tested card, and so did `play/` before the change mentioned below. `play/`, `shooting/` and `focusaid/` build with `cargo build --release`; for `menu/`:

```sh
rustc --edition 2021 --crate-name menu --crate-type bin --target armv7r-none-eabi -C panic=abort -C opt-level=s -C lto=fat -C codegen-units=1 -C target-cpu=cortex-a9 -C target-feature=-d32,-vfp2,-neon,+soft-float -C relocation-model=static -C link-arg=-Tsrc/link.ld -C link-arg=--build-id=none -C link-arg=--gc-sections --emit link=menu.elf src/main.rs
```
(with the files of `menu/` in a folder `src/`).

In `play/src/pagina.rs` the labels of the information page are replaced by `LABEL1`, `LABEL2` and so on, because they are words of the camera; `play` therefore gives exactly the same bytes only after you put them back.

`letters/` shows how the drawings are made (`beelden14.py`: sizes and texts; `glief.py`: Lato and the dark edge; `plaats14.py`: puts them in the free places). It is there to read: to run it you need the picture section of the previous version, which contains firmware, and a small viewer that is not here.

`shooting/shooting.py` and `focusaid/focusaid.py` show which jumps and words of the camera are changed.

Not here as source: `removed-screens`, `tables` and `addresses` are single changed words (new jump targets, numbers and addresses). Two small routines in `speed.part` (the shutter time limit and the old 64-bit division) are rewrites in the middle of routines of the camera; their source would show the camera's code around them.
