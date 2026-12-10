# Edit CBM: notes for Claude

A text and BASIC editor for Commodore computers (PET, VIC-20, C64, C128;
maybe C16/Plus4 later), built from Edit Atari (`~/Coding/edit_atari`,
github.com/Calab/edit_atari). Started 2026-11-25. GPL-3.0-or-later, as
Edit Atari. Repository: github.com/Calab/edit-cbm. Edit CoCo
(`~/Coding/edit-coco`) was built from this code; all three are
maintained separately.

**Start by reading `private/notes/HANDOFF.md`** (where the work stands), then
`private/notes/PLAN.md` and `SYSTEMS.md` (the agreed plan and every answer
Steve has given).

## Layout
- `apps/edit-cbm`: `main.rs` (the `AppSpec`: name, help text, file types,
  `INTROS`, `find_dir`), `disk.rs` (D64/D71/D81, the only code that uses
  cbm-disk).
- `crates/retro-core`: machine-neutral editor: `Document`, `Editor`,
  `Layout`, `Machine` / `FileFormat` traits, search, tabs, clipboard,
  colour/attribute codes, PDF printing.
- `crates/cbm`: everything Commodore: PETSCII, the six systems (`model.rs`),
  the BASIC dialects (`basic.rs`), keyboard rules, fonts, palette.
- `crates/retro-sdl`: the window, menus, dialogs and pages (`app.rs`,
  `view.rs`, `menu.rs`, `prefs.rs`, `config.rs`, `hexview.rs`,
  `image_page.rs`, `new_image.rs` ...).
- `tools/fontgen`, `assets/` (Pet Me fonts, icons), `packaging/`,
  `samples/`, `.github/workflows/build.yml`.
- Keep machine-specific code behind the `Machine` / `FileFormat` traits.

## Status (2026-12-06)
Version 1.5.1 (tag `v1.5.1`; the workflow builds nine packages from each
`v*` tag; push `main` first, then the tag). It adds the free cursor, the
status bar extension, the standard F keys, the Mac Option+Command chords
and F11 / Shift+F11 (1.5.0); 1.5.1: pasting overwrites in overwrite mode
(first line overwrites, the rest are inserted). Push only after asking Steve. Untested by hand: the
Mac chords, F11 with Fn, and the Apple silicon `.dmg` (Steve has no such
Mac).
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
- **Free cursor** (View > Free Cursor, F5, Preferences; off by default; works
  in fixed and window width; not in hex view or text boxes): the cursor moves into empty space past a
  line's end or below the last line; spaces (in programs too) and blank
  lines are added only on typing, Space, Enter, Tab or paste, as one undo
  step. Right at the screen edge goes to the next line (stops at the last
  line's edge); Left at the left edge goes to the right edge of the line
  above. Code: `Editor::free`, `free_step`, `click_screen`, `realize`; a
  click that stays in its cell is a click (`drag_cell`). Plan:
  `private/notes/FREECURSOR.md`; tests `crates/cbm/tests/free_cursor.rs`.
- **Status bar** shows the format and its extension (`BASIC 2 .PRG`,
  `PETSCII .SEQ`).
- **Image page:** Rename... (F2) and Delete... (Delete key) on both Open
  and Save pages (locked files refused; Delete confirms, Cancel default,
  warns if the open document came from the file); Save to Image with no
  image shows the empty page (New Image reachable); New Image has
  Choose Folder... and a File name box and writes the image directly
  (refuses an existing file; no OS Save dialog). Plan:
  `private/notes/IMAGES-EDIT.md`.
- **Packaging (1.2.0):** each release has a `.deb` (`packaging/linux/
  build-deb.sh`), a `.rpm` (`build-rpm.sh`, same files; built and
  inspected on Ubuntu with rpmbuild, not yet installed on Fedora), a Windows Inno Setup installer (`packaging/windows/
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
- **Function keys and Mac chords (the same plan in all three Edit
  projects):** F1 help, F2 save, F3 / Shift+F3 find next / previous, F4
  columns, Shift+F4 line numbers, F5 free cursor, F6 show codes,
  Shift+F6 highlight codes, Shift+F7 act on codes, F7 charset, F8 hex,
  F9 Preferences, F10 menus. The machine's f1-f8 are CTRL+F1-F8; F11 /
  Shift+F11 also type f4 / f6 ($8A / $8B). On a Mac the F keys need Fn, so
  Option+Command chords: K help, C columns, L line numbers, R free cursor,
  O show codes, T highlight, A act on codes, I charset, X hex view; ⌘S,
  ⌘G / ⇧⌘G and ⌘, are the usual ones. Use the LEFT Option: the right is
  C= by default. Code: `App::key_down` (`fkey`, the Shift+F block, and the
  `editor_ctrl` block for chords), `menu::shortcut_text` (what menus show
  on a Mac), the help in `view.rs` and `main.rs`, and the README. Keep
  these in step when adding a key. Only plain F keys act, except
  Shift+F3 / F4 / F6 / F7. F6 and Shift+F6 are machine-specific, so their
  chords differ by project (here O and T; Edit Atari and Edit CoCo use B
  for Shift+F6).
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
  Steve's Commodore collection is mounted at `/mnt/NAS_Storage/Retro
  Computing & Emulation/Commodore/` (one folder per system: C64, C128,
  PET, `VIC 20`, and Amiga, which we don't use); disk and cartridge images
  are in each system's `! Software` folder. Searching the whole NAS is
  slow; copy files used for testing into `private/samples/`.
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

## Releasing
Bump the workspace `version` in `Cargo.toml`, the README package table and
the example in the `.iss` header, commit, then tag `git tag -a vX.Y.Z`.
Pushing a `v*` tag makes the workflow build and publish nine packages
(`.deb`, `.rpm`, Inno Setup `.exe`, two `.dmg`, archives); Steve pushes `main` and
then the tag, so two Actions runs is expected. The Inno Setup `AppId` GUID
must never change. There is no Apple Developer account, so the README
explains the Gatekeeper workaround.

## Working with Steve
- Steve Norton, the author: expert in the 8-bit machines, new to Rust;
  explain cargo steps plainly. VS Code on Ubuntu.
- **Agree a plan before building anything new.** Write it in `private/notes/`, ask,
  wait for answers. (Starting too soon once was a problem.)
- Commit only when asked; end messages with the Co-Authored-By line given
  in the session. **Push only after asking Steve first** (since
  2026-11-30; he used to push himself). `gh` is installed and logged in
  as Calab (`gh run list`, `gh run watch`, `gh release view`).
- Scratch files for Steve to review (screenshots, drafts) go in this
  project's `tmp/` (git-ignored, may be emptied any time), not the
  session scratchpad. Keep test settings out of `~/.config` by pointing
  `XDG_CONFIG_HOME` at a scratch folder.
- **Names:** "Edit CBM" wherever people read it; dashes, not
  underscores, in every internal name (packages `retro-core`,
  `retro-sdl`, `edit-cbm`; executable and config folder `edit-cbm`).
  Rust code still says `retro_core` etc.; Cargo maps that itself.
- About box: "Author: Steve Norton and Claude AI", "Copyright © 2026
  Steve Norton" (workspace `authors`).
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
- **Edit Atari** (`~/Coding/edit_atari`) and **Edit CoCo**
  (`~/Coding/edit-coco`) keep their own `retro-core` / `retro-sdl`; this
  project has its own copies, maintained separately (Steve's choice).
  Port changes by hand. Change either project only when Steve asks; if
  work here means they should be updated too, suggest it.
