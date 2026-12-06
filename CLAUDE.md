# Edit CBM: notes for Claude

A text and BASIC editor for Commodore computers (PET, VIC-20, C64, C128;
maybe C16/Plus4 later), built from Edit Atari (`~/Coding/atari_editor`,
github.com/Calab/edit_atari). Started 2026-11-25. GPL-3.0-or-later, as
Edit Atari. Repository: github.com/Calab/edit-cbm (Steve creates it).

**Start by reading `private/notes/HANDOFF.md`** (where the work stands), then
`private/notes/PLAN.md` and `SYSTEMS.md` (the agreed plan and every answer
Steve has given).

## Status (2026-12-01)
Version 1.4.0, prepared (1.3.0 and 1.2.0 were released: Steve pushed tag `v1.2.0`; the workflow built
and published all eight packages). All on `main`; nothing is pushed from
here (push only after asking Steve). Tags `v*` build the release packages.
- **No Snap, no Flatpak / Flathub (Steve, 2026-12-01):** Flathub's
  generative-AI policy forbids "AI-generated or AI-assisted" manifests and
  wants AI-built code disclosed, and Steve will not use platforms that
  reject AI-assisted work. Releases are on GitHub only (archives plus
  installers). Don't propose store packaging again. (A Flatpak was built
  and tested, then removed; `private/notes/FLATPAK.md` is the history.)
- **Samples:** `samples/` holds only our own files, all shipped in every
  package (the .deb in `/usr/share/edit-cbm/samples`, found with
  `find_dir`); Help > Copy Samples... copies them to a folder the user
  picks, asking before replacing differing files. Third-party samples now
  live in `private/samples`.
- **Free cursor (2026-12-05):** F5 / View > Free Cursor / Preferences, off by
  default: the cursor moves into empty space (past a line's end, below the
  last line); spaces and blank lines are added only on typing or paste. At
  the right edge Right goes to the next line (stays on the last). Off in
  hex view and text boxes. Plan: `private/notes/FREECURSOR.md`; tests
  `crates/cbm/tests/free_cursor.rs`. The status bar shows the format's
  extension (`BASIC 2 .PRG`).
- **Image page:** Rename... (F2) and Delete... (Delete key) on both Open
  and Save pages (locked files refused; Delete confirms, Cancel default,
  warns if the open document came from the file); Save to Image with no
  image shows the empty page (New Image reachable); New Image has
  Choose Folder... and a File name box and writes the image directly
  (refuses an existing file; no OS Save dialog). Plan:
  `private/notes/IMAGES-EDIT.md`.
- **Packaging (1.2.0):** each release has a `.deb` (`packaging/linux/
  build-deb.sh`), a Windows Inno Setup installer (`packaging/windows/
  edit-cbm.iss`) and a `.dmg` per Mac, beside the `.tar.gz` / `.zip`
  archives. The .deb puts the Pet Me fonts in `/usr/share/edit-cbm/assets/
  fonts/Pet-Me` (`find_dir` in `main.rs` looks there); they are not
  installed as system fonts. No Snap: its sandbox blocks network drives.
  The Inno Setup `AppId` GUID must never change. When bumping the
  version, also change the README package table and the example in the
  `.iss` header. Help > GitHub Releases opens `<repository>/releases`
  (`AppSpec.repository`, from `Cargo.toml`). The .deb was tested on Linux;
  the Windows installer and .dmg built in the workflow only.
- **Systems:** C64, VIC-20, PET / PET 8032 and C128 (40 and 80 columns),
  each window one system and switchable (System menu, settings kept per
  system; a program stays a program when switching). VIC-20 pixels are
  drawn twice as wide, 80-column ones half as wide.
- **Keyboard:** each KERNAL's tables. CTRL = right Ctrl (either Control
  key on a Mac; Preferences can leave the left one to macOS); C= = right
  Alt (or right Option; Preferences can make it AltGr); **left Alt is the
  system's** (Alt+letter opens menus). CTRL+Space = Shift+Space ($A0);
  PET: CTRL+Backspace = shifted left arrow ($DF), since desktops take
  Alt+` and Alt+Space. `RETRO_EDITOR_LOGKEYS=1` prints key events.
- **BASIC:** tokenized 1, 2, 4, 7 and Simons' BASIC open and save as PRG,
  matching VICE / the cartridge byte for byte. C128 programs load at
  $1C01 or $4001 (graphics area); too-big checks for both.
- **Function keys (2026-12-05, same plan for Edit Atari/CoCo):** F1 help,
  F2 save, F3/Shift+F3 find, F4 columns, Shift+F4 line numbers, F5 free
  cursor, F6 show codes, Shift+F6 highlight, F7 charset, Shift+F7 act on
  codes, F8 hex, F9 prefs, F10 menus. Mac: ⌥⌘K C L R O T I A X for
  help, columns, line numbers, free cursor, show, highlight, charset,
  act, hex. The machine's f1-f8 are CTRL+F1-F8 (no Shift
  needed); F11 / Shift+F11 also type f4 / f6 ($8A / $8B).
- **Menus:** File, Edit (with Preferences), View (zoom, columns, line
  numbers, Show/Highlight/Act on Codes, Fonts, second charset, Hex View
  F8), System, Help. No Options menu.
- **Introductions:** `samples/Introduction-{C64,VIC20,PET-40,PET-80,
  C128-40,C128-80}.SEQ` (ours, tracked) are embedded in the program
  (`INTROS` in `apps/edit-cbm/src/main.rs`). Help > Introduction opens the
  current system's as an untitled document named INTRODUCTION; the first
  run (no `settings.txt`, no file named) opens it on the C64.
  `private/notes/make_intro.py` generates them (the C64 one only if missing; it is
  hand-tweaked). Plan: `private/notes/INTRO.md`.
- **Image Manager** over cbm-disk (D64/D71/D81), LOAD"$" listing view;
  dropping a disk image opens it.
- **Hex view** (View > Hex View, F8): the buffer as Save would write it,
  8 bytes a row (4 on the VIC-20), addresses for programs, offsets for
  text. The character column shows each byte as a screen code (as if
  written to the screen; $80 and up reversed). Read-only; Print to PDF with it
  open prints the whole dump (header "NAME (Hex): $first-last"; no line
  numbers); Copy takes the
  whole dump as PETSCII (the characters as drawn, without reverse).
- **Print to PDF:** monochrome or colour as the screen shows it, white or
  screen-colour paper (lightness capped on white), codes hidden/shown and
  highlighted as on screen; 80-column characters print half width and
  the VIC-20's double width, as on screen.
- **Other:** Export/Import in Commodore terms, Save As adds the extension,
  clearer save warnings (a "This file contains:" list), find shows
  "Not found", icons and Linux/macOS packaging, README.
- **Fonts:** characters are the **Pet Me** TTFs (Kreative Software, free
  use licence, `assets/fonts/Pet-Me`: PetMe64, PetMe128, PetMe), rasterized
  at 8 px when the program starts (`font::set_from_outline`; per-model
  `ttf_file`/`ttf_sets`, matching the VICE ROMs byte for byte). Load
  order: Pet Me, then the user's own bitmap `C64.bin`, `VIC20.bin`,
  `PET.bin`, `C128.bin` in the settings folder (replaces it); boxes if
  neither. View > Fonts takes bitmap ROMs and Pet Me-layout
  TTF/OTF. Packages ship the fonts and `FreeLicense.txt` (not GPL; they
  may not be modified). `fonts-dev` is no longer read (still git-ignored).
  Icons are in `assets/icons` (regenerating from Pet Me 64 gives identical
  files; README says how). `private/` (git-ignored: never commit it
  or let it reach GitHub; fine to read) is where files to keep but not
  share go; write them there when Steve says so or they shouldn't be
  shared. `tmp/` is only a scratchpad that
  may be emptied any time; plans and notes to keep go in `private/notes/`. Plan: `private/notes/FONTS.md`.
- Third-party sample disks and programs (the repo is public) live in
  `private/samples/` (git-ignored, never committed). `samples/`
  holds only our own files, which every package ships.
- **Tested by Steve (2026-11-29):** Windows and Mac Intel builds (fonts,
  Shift+C= incl. Mac Right Option, Windows language-switch popup
  suppressed, Mac font 2 pt smaller). **No Apple silicon machine to test
  on**; it shares the code.
- **Open items (2026-11-29):** releases are built by the workflow on `v*`
  tags Steve pushes; cbm-disk is pinned to its tag `v1.0.0` (commit
  e12b4fe). Check the Mac `Contents/Resources` and Linux
  `install.sh` font paths on a real machine. Dropped for good (Steve,
  2026-11-30): Copy As standard Unicode, binary-file detection. Done 2026-11-29 (see git
  log): Shift+CTRL+2 8 = on the C64 family, F1 help for them and F8, PDF
  proportions (80-column half width, VIC-20 double), hex view Copy (the
  whole dump as PETSCII, one line a row).
- Per-topic notes and decisions: `private/notes/COLOURS.md`, `MULTISYSTEM.md`,
  `PET.md`, `BASIC.md`, `SIMONS.md`, `IMAGES.md`, `C128.md`, `HEXVIEW.md`,
  `PRINT.md`.

## Working with Steve
- Steve Norton, the author: expert in the 8-bit machines, new to Rust;
  explain cargo steps plainly. VS Code on Ubuntu.
- **Agree a plan before building anything new.** Write it in `private/notes/`, ask,
  wait for answers. (Starting too soon once was a problem.)
- Commit only when asked; end messages with the Co-Authored-By line given
  in the session. **Push only after asking Steve first** (since
  2026-11-30; he used to push himself). `gh` isn't installed.
- Scratch files for Steve to review (screenshots, drafts) go in this
  project's `tmp/` (git-ignored, may be emptied any time),
  not the session scratchpad.
- **Names:** "Edit CBM" wherever people read it; dashes, not
  underscores, in every internal name (packages `retro-core`,
  `retro-sdl`, `edit-cbm`; executable and config folder `edit-cbm`).
  Rust code still says `retro_core` etc.; Cargo maps that itself.
- **Mimic the real Commodore machines** as closely as is practical, and
  check against VICE (x64sc, xvic, xpet, x128, petcat, c1541 are
  installed; ROMs in `/usr/local/share/vice`).
- **Follow Edit Atari's approach** unless there's a reason not to. If it
  shows a shortcoming, note it for Steve (he updates Edit Atari himself).
- CI should pass `cargo fmt --check`, `cargo clippy --workspace
  --all-targets -- -D warnings` and `cargo test --workspace`.

## Related projects
- **cbm-disk** (`~/Coding/cbm-disk`, github.com/Calab/cbm-disk): Steve's
  crate for D64/D71/D81 images, built for this editor. Link it exactly as
  Edit Atari links atari-disk: a git dependency pinned to a tag
  (`tag = "v1.0.0"` in `apps/edit-cbm/Cargo.toml`; for a newer release
  change the tag, then `cargo update -p cbm-disk`). Its `src/volume.rs` documents the API.
- **Edit Atari** keeps its own `retro_core`/`retro_sdl`; this project has
  its own copies, maintained separately (Steve's choice). Don't change
  Edit Atari from here.
