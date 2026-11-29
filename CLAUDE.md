# Edit CBM: notes for Claude

A text and BASIC editor for Commodore computers (PET, VIC-20, C64, C128;
maybe C16/Plus4 later), built from Edit Atari (`~/Coding/atari_editor`,
github.com/Calab/edit_atari). Started 2026-11-25. GPL-3.0-or-later, as
Edit Atari. Repository: github.com/Calab/edit-cbm (Steve creates it).

**Start by reading `tmp/HANDOFF.md`** (where the work stands), then
`tmp/PLAN.md` and `tmp/SYSTEMS.md` (the agreed plan and every answer
Steve has given).

## Status (2026-11-28)
All on `main`, 12 commits (last e0ea1ee); no remote pushed from here.
- **Built and committed:** C64, VIC-20, PET / PET 8032 and C128 (40
  and 80 columns), each window one system and switchable (System menu,
  settings kept per system). Keyboards follow each KERNAL's tables
  (CTRL = right Ctrl, C= = left Alt). Colour and RVS codes act and can be
  hidden (Show Codes F5, Act on Codes F6, Highlight Codes Shift+F5,
  charset F7 or Shift+C=). Tokenized BASIC 1, 2, 4, 7 and Simons' BASIC
  open and save as PRG, matching VICE / the cartridge byte for byte. The
  Image Manager works over cbm-disk (D64/D71/D81). Window minimum 704 x
  600.
- **Done but not committed:** Export in Commodore terms (Unicode /
  Standard / ASCII) and Import reading `{$hh}` tags back (unknown
  characters become `?` and are counted); icons from the C64 ROM's A,
  Linux and macOS packaging, CI packaging them; full README; new samples
  per system.
- **Under way, not committed:** the `LOAD"$"` listing view in the Image
  Manager ("As LOAD"$" lists" switch; `DiskVolume::listing`,
  `retro_core::disk::Listing`), checked against a VICE disk in
  `apps/edit-cbm/tests/data/`.
- **Fonts (2026-11-28):** Steve has `C64.bin`, `VIC20.bin`, `PET.bin`,
  `C128.bin`, byte-for-byte copies of the Commodore ROMs in VICE; he
  chose to use them anyway, as VChar64 and cbm-font-editor do. They're
  kept in `private/fonts/` (git-ignored, with all of `/private`). The
  program reads fonts at start-up (not built in) from `assets/fonts`,
  then `assets/fonts/fonts`, then `fonts-dev` (`load_fonts` in
  `main.rs`, `Model.font_file`); it doesn't look in `private/` yet.
  Whether to commit or package them is Steve's call: ask first.
- Third-party sample disks and programs in `samples/C64`, `C128`, `PET`,
  `VIC-20` stay uncommitted (Steve, 2026-11-28): the repo is public. Print ignores colours. `{` `}` and
  C64 Shift++ have no key. C16/Plus4 maybe later.
- Per-topic notes and decisions: `tmp/COLOURS.md`, `MULTISYSTEM.md`,
  `PET.md`, `BASIC.md`, `SIMONS.md`, `IMAGES.md`, `C128.md`.

## Working with Steve
- Steve Norton, the author: expert in the 8-bit machines, new to Rust;
  explain cargo steps plainly. VS Code on Ubuntu.
- **Agree a plan before building anything new.** Write it in `tmp/`, ask,
  wait for answers. (Starting too soon once was a problem.)
- Commit only when asked; end messages with the Co-Authored-By line given
  in the session. **Never push**: Steve pushes himself. `gh` isn't
  installed.
- Files for Steve to review go in this project's `tmp/` (git-ignored),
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
  Edit Atari links atari-disk: a git dependency (Cargo.lock pins a
  commit; `cargo update -p cbm-disk` after Steve pushes a change; pin to
  a tag at release). Its `src/volume.rs` documents the API.
- **Edit Atari** keeps its own `retro_core`/`retro_sdl`; this project has
  its own copies, maintained separately (Steve's choice). Don't change
  Edit Atari from here.
