# Edit CBM

A text and BASIC editor for Commodore 8-bit computer files, for Linux,
Windows and macOS. It edits PETSCII text (`SEQ` files) and tokenized BASIC
programs (`PRG` files) for the C64, VIC-20, PET and C128, in each machine's
own screen, colours and keyboard, and reads and writes the files on D64, D71
and D81 disk images.

It is built from [Edit Atari](https://github.com/Calab/edit_atari), and works
the same way wherever the machines allow.

Characters are drawn from the Pet Me fonts (see
[Character sets](#character-sets)).

<p align="center"><img src="assets/screenshots/C64.png" width="560" alt="Edit CBM showing its introduction on the C64"></p>

<details>
<summary>More screenshots</summary>

The same text on the C128 in 80 columns, and on the PET:

<p><img src="assets/screenshots/C128-80.png" width="560" alt="The introduction on the C128, 80 columns"></p>
<p><img src="assets/screenshots/PET-40.png" width="560" alt="The introduction on the PET, green on black"></p>

Show Codes reveals the control characters, and they can be highlighted:

<p><img src="assets/screenshots/C64-control-codes.png" width="560" alt="The C64 introduction with its control codes shown and highlighted"></p>

</details>

## Installing

Download the package for your computer from the
[Releases](https://github.com/Calab/edit-cbm/releases) page (or a build
from the Actions page):

| Package                                          | For                                                    |
|--------------------------------------------------|--------------------------------------------------------|
| `edit-cbm-1.5.2-windows-x86_64-setup.exe`        | Windows 10 and 11: installer                           |
| `edit-cbm-1.5.2-windows-x86_64.zip`              | Windows 10 and 11: unzip and run, nothing installed    |
| `edit-cbm-1.5.2-macos-apple-silicon.dmg`         | Macs with M1 or later chips, macOS 11 or later         |
| `edit-cbm-1.5.2-macos-apple-silicon.zip`         | Macs with M1 or later chips: unzip and run            |
| `edit-cbm-1.5.2-macos-intel.dmg`                 | Older Macs with Intel processors, macOS 10.13 or later |
| `edit-cbm-1.5.2-macos-intel.zip`                 | Older Macs with Intel processors: unzip and run        |
| `edit-cbm-1.5.2-linux-x86_64.deb`                | 64-bit Debian, Ubuntu, Mint and the like: installer    |
| `edit-cbm-1.5.2-linux-x86_64.rpm`                | 64-bit Fedora, openSUSE and the like: installer        |
| `edit-cbm-1.5.2-linux-x86_64.tar.gz`             | Any 64-bit Linux: unpack and run `install.sh`          |

- **Windows**: run the setup program and follow the steps. It adds *Edit
  CBM* to the Start menu (and, if you ask, the desktop), and can be
  removed in Settings > Apps. Or unzip the `.zip` anywhere and run
  `edit-cbm.exe`. The program isn't signed, so Windows treats the
  download as untrusted and may refuse to run it. Right-click the setup
  program (or, from the `.zip`, `edit-cbm.exe` once unzipped), choose
  *Properties*, tick *Unblock* at the bottom of the General tab and click
  *OK*; then run it.
- **macOS**: open the `.dmg` and drag *Edit CBM* to Applications. The app
  isn't notarized by Apple, so the first time macOS refuses to open it:
  open *System Settings > Privacy & Security*, scroll down and click
  *Open Anyway* (on older macOS, right-click the app and choose *Open*).
  Or unzip the `.zip` for your Mac anywhere and run *Edit CBM* from the
  folder; nothing is installed, and the same first-time steps apply.
- **Linux, `.deb`**: double-click it, or run
  `sudo apt install ./edit-cbm-1.5.2-linux-x86_64.deb`. *Edit CBM*
  appears in the applications menu; `sudo apt remove edit-cbm` removes it.
- **Linux, `.rpm`**: run `sudo dnf install ./edit-cbm-1.5.2-linux-x86_64.rpm`
  (on openSUSE, `sudo zypper install ./edit-cbm-1.5.2-linux-x86_64.rpm`).
  `sudo dnf remove edit-cbm` removes it.
- **Linux, `.tar.gz`**: unpack it and run `./install.sh` in its folder.
  That puts the program in `~/.local/bin` and adds *Edit CBM* to your
  applications menu with its icon. Or just run `./edit-cbm` from the
  folder.

**Sample files** come with every package. Help > Copy Samples... copies
them into an *Edit CBM Samples* folder inside the folder you choose
(where the program is installed may be read-only), asking before it
replaces a file that differs.

There is no Snap package: Snaps can't reach network drives or folders
outside your home folder, which Commodore files often live on.

## Usage

```
edit-cbm FILE.PRG
```

If the file doesn't exist it is created when you save (Ctrl+S), as a
program if its name ends in `.PRG`. You can also start the editor without
a file and use File > Open.

## Features

- **Six systems**, chosen from the System menu, each window its own: C64,
  VIC-20, PET (40 columns), PET 8032 (80 columns), C128 (40 columns) and
  C128 80 (80 columns). Each has its own screen width, colours, keyboard
  and settings. Opening a program switches the window to the machine it's
  for.
- **All 256 PETSCII codes** in the machine's Graphics and Mixed case
  character sets (F7 or Shift+C= switches between them).
- **Colour and control codes act as on the machine**: the text after
  `{RED}` is red, after `{RVS ON}` reversed (until `{RVS OFF}`), and on the
  C128's 80-column screen underline, flash and the character set change
  per character. The codes themselves stay visible, each in the colour it
  sets, or:
  - **F6** hides every control code outside quotes, so the screen looks
    as the machine would show the text;
  - **Shift+F6** shows the codes in a colour of their own;
  - **Shift+F7** (View > Act on Codes) shows the text in the screen's
    colours, codes only.
- **The machine's keyboard on a PC keyboard**, taken from each machine's
  own ROM tables:
  - **Right Ctrl** is the CTRL key and **right Alt** the C= key.
    CTRL+1-8 and C=+1-8 type the colours, CTRL+9 and 0 RVS ON and OFF,
    C=+letter the graphics. **Left Alt** is always left to the system
    (Alt+letter opens the menus). Keyboards where right Alt is AltGr, and
    types characters, can turn the C= key off in Edit > Preferences. On a Mac, CTRL is either Control key (laptops
    have no right one; Preferences can leave the left one to macOS) and C=
    is the right Option key. A PC laptop with
    no right Ctrl can't type CTRL codes from its own keyboard.
  - The cursor keys, Home, Insert and Delete edit; with CTRL held they type
    their codes instead ({DOWN}, {CLR}, {INST}...), as do CTRL+F1 to F8.
  - Keys the PC lacks: `` ` `` is ←, `^` is ↑, `\` is £, `~` is π.
  - PET: the graphics keyboard; right Alt types the graphic on each key,
    Tab is RVS. C128: Esc is ESC, F12 HELP.
  - Help > Keyboard Help (F1) lists each system's keys.
  - Help > Introduction opens a short introduction written for the system you
    are in (the first time the program runs, the C64's opens by itself).
- **Function keys** for the editor: F1 help, F2 save, F3 / Shift+F3 find
  next / previous, F4 columns, Shift+F4 line numbers, F5 free cursor,
  F6 show codes, Shift+F6 highlight codes, F7 character set, Shift+F7 act
  on codes, F8 hex view, F9 preferences, F10 menus. The machine's own
  function keys are CTRL+F1 to F8, and F11 and Shift+F11 type f4 and f6
  too. On a Mac each editor key also has
  ⌥⌘ and a letter (the left Option key, as the right one is C=; laptops
  need Fn for the F keys): K help, C columns,
  L line numbers, R free cursor, O show codes, T highlight codes,
  I character set, A act on codes, X hex view; ⌘S saves and ⌘, opens
  Preferences.
- **Tokenized BASIC**, stored exactly as typing the lines in on the machine
  would: BASIC 2.0 (C64, VIC-20, PET), BASIC 4.0 and 1.0 (PET), BASIC 7.0
  (C128) and Simons' BASIC (C64). Each tokenizer is ported from the
  machine's (or cartridge's) own ROM and checked byte for byte against
  programs typed into VICE.
- **Disk images**: open and save files on D64, D71 and D81 images, in
  1581 partitions too, with their file types; make new images.
- **Hex view** (View > Hex View, F8): the bytes the file would be saved as,
  8 to a row (4 on the VIC-20), with addresses for programs and offsets
  for text. The character column shows each byte as a screen code, as if
  written to the screen; Shift+C= switches character set. Print to PDF
  prints the whole dump, and Copy takes it as text.
- 40 columns (22 on the VIC-20, 80 on the PET 8032 and C128 80), or
  wrapping at the window width (F4).
- A free cursor (F5 or View > Free Cursor, off by default): the cursor can go
  past the end of a line or below the last line, and spaces and blank
  lines are added only when you type or paste there.
- Line numbers beside the screen (Shift+F4 or View > Line Numbers), a line-length
  warning at the screen editor's logical line, Find and Replace, Go to
  Line, Print to PDF (monochrome, or in the screen's colours on white
  or the screen's background; with the hex view open it prints the whole
  hex dump), undo and redo, and copy and paste with the PC.

## Systems

| System | Screen | Colours at power-on | BASIC | Programs load at |
|---|---|---|---|---|
| C64 | 40 columns | light blue on blue | 2.0, Simons' BASIC | `$0801` |
| VIC-20 | 22 columns | blue on white, cyan border | 2.0 | `$1001`, `$0401` (+3K), `$1201` (+8K and up) |
| PET | 40 columns | green on black | 4.0, 2.0, 1.0 | `$0401` |
| PET 8032 | 80 columns | green on black | 4.0, 2.0, 1.0 | `$0401` |
| C128 | 40 columns | light green on dark grey | 7.0 | `$1C01` |
| C128 80 | 80 columns | light cyan on black | 7.0 | `$1C01` |

The 80-column screens draw each character's full 8x8 pixels at half the
width. Each system keeps its own colours, character set, fonts and
line-length warning (Edit > Preferences).

## File types

| Extension | What it is |
|---|---|
| `.PRG` | A BASIC program, tokenized as the machine saves it |
| `.SEQ` | PETSCII text: a carriage return (`$0D`) ends each line |
| `.TXT` | The same |

- **Opening** reads a program as `LIST` shows it, and picks the machine
  from where it loads. Anything that isn't a program opens as PETSCII
  text, byte for byte.
- **Saving a program** tokenizes each line as typing it in would:
  keywords outside quotes, `REM` and `DATA`, `?` as PRINT, abbreviations
  (`gO` is GOTO); lines sorted by number, and a number alone deletes its
  line. Save warns first about lines it can't store and characters BASIC
  would drop.
- **Memory**: a program bigger than its machine's BYTES FREE gets a
  warning; on the VIC-20 it can be moved to a larger memory set-up. A new
  VIC-20 program asks which set-up it's for.
- **Machine code after a program** (a `SYS` loader) is kept and saved after
  it again; opening offers to strip it off.
- **File > Save Listing As** saves a program as PETSCII text, control codes
  and all; open it later and save it as `.PRG` to tokenize it again.
- **File > Export** writes PC text: Unicode (every character exact, as the
  clipboard has them), Standard (any font; graphics become `?`) or ASCII
  (other codes as tags such as `{$93}`). **File > Import** reads PC text
  back as PETSCII.

Help > File Types has the details.

## Disk images

File > Open from Image and Save to Image read and write the files on
CBM DOS disks:

| Image | Drive |
|---|---|
| `.D64` | 1541 (35 or 40 tracks) |
| `.D71` | 1571 |
| `.D81` | 1581, with its partitions as directories |

- The file list shows each file's type (`PRG`, `SEQ`, `*PRG` not closed,
  `PRG<` locked), blocks and bytes; the disk's name and ID are above the
  directories.
- A file opened from an image stays linked to it: Save writes it back,
  keeping its type. Save to Image chooses PRG, SEQ or USR.
- Rename... (F2) and Delete... (the Delete key) change the selected file
  or directory in the image. Delete always asks first (Cancel is the
  default) and warns if the document you're editing came from that file;
  locked files are refused, and a directory must be empty.
- Save to Image with no image yet shows the page, so New Image can be
  pressed without choosing an existing image first.
- Create Directory makes a 1581 partition (3 tracks or more). New Image
  makes a blank 1541, 1571 or 1581 disk with a name and ID, in the
  folder (Choose Folder...) and file name you give; it never overwrites a
  file.
- An image file that's read-only on the PC is never changed. Don't save to
  an image mounted in an emulator: it keeps its own copy and can write it
  back over the editor's changes.

The disk images are handled by
[cbm-disk](https://github.com/Calab/cbm-disk).

## Character sets

Characters are drawn from the **Pet Me** fonts by Kreative Software
(`assets/fonts/Pet-Me`: Pet Me 64 for the C64, Pet Me 128 for the C128,
Pet Me for the PET and VIC-20). They are outline fonts, drawn at 8 pixels
into the 8 x 8 bitmaps the editor uses, which gives exactly the
machines' own shapes. They are not covered by Edit CBM's licence: see
`FreeLicense.txt` in that folder. Release packages carry them.

You can use other character sets instead:

- **View > Fonts** loads a font file for each set: a **bitmap** character
  ROM or your own character set (4096 bytes for a C64, VIC-20 or C128,
  2048 for a PET; 1024 bytes gives one set's characters), or a **TrueType
  or OpenType font** laid out as Pet Me is (128 characters for each set,
  in screen-code order, at U+E000 and U+E100; the PET's second set is at
  U+E080 and the VIC-20's are at U+E200 and U+E300). Bitmap files are the
  easy way to make your own set with a character editor such as VChar64.
- **Your own bitmap files in the settings folder** are loaded at start-up
  after Pet Me, replacing it: `C64.bin`, `VIC20.bin`, `PET.bin` and
  `C128.bin` (a longer file gives its first part: the first 4096 bytes of
  the C128's 8K ROM, the first 2048 of a 4K PET ROM). The settings folder
  is `~/.config/edit-cbm` on Linux, `%APPDATA%\edit-cbm` on Windows and
  `~/Library/Application Support/edit-cbm` on a Mac.

The program looks for the Pet Me fonts (`assets/fonts/Pet-Me`) beside itself, in a folder above it,
in a Mac app's `Contents/Resources`, or (on Linux) in `~/.local/share/edit-cbm`
(after `install.sh`) or `/usr/share/edit-cbm` (the `.deb` and `.rpm`).

## Building

Install Rust from <https://rustup.rs> and CMake, then:

```
cargo build --release -p edit-cbm
```

The program is written to `target/release/edit-cbm`. SDL2 is compiled from
source and linked in, so the result doesn't need SDL installed.

On Linux, building SDL needs the X11/Wayland/audio development packages;
see `.github/workflows/build.yml` for the list. GitHub Actions builds Linux,
Windows and macOS (Apple Silicon and Intel) packages on every push; pushing
a version tag such as `v1.0.0` also publishes them as a GitHub Release.

The icons in `assets/icons` (PNG sizes, `.ico` for Windows, `.icns` for
macOS) are the C64's `A` in its power-on colours, already made and committed. To make them again (the result is the same
as Pet Me 64's `A`):

```
cargo run -p fontgen -- build assets/fonts/Pet-Me/PetMe64.ttf E000 128 c64.bin
cargo run -p fontgen -- icon c64.bin 01 2E2C9B 706DEB assets/icons/edit-cbm
```

### Developing in VS Code

Open the folder in VS Code and install the recommended extensions when
prompted (rust-analyzer, CodeLLDB, Even Better TOML). Then press **F5** to
build and run the editor on `samples/Introduction-C64.SEQ`, or pick "Edit CBM:
choose a file" in the Run and Debug view.

## Project layout

| Path | Contents |
|---|---|
| `crates/retro-core` | Machine-independent editor: document, layout, colour codes, keyboard and disk image interfaces |
| `crates/retro-sdl` | SDL2 window, drawing, pages and settings |
| `crates/cbm` | Commodore specifics: PETSCII, the models, keyboards, BASIC dialects |
| `apps/edit-cbm` | The program, and its disk images (through the cbm-disk library) |
| `tools/fontgen` | Makes the icons (and converts pixel fonts to character sets) |
| `assets/` | The interface font, the Pet Me fonts and program icons |
| `packaging/` | Release extras: Linux menu entry, .deb and .rpm builders, Windows Inno Setup script, macOS app details |
| `samples/` | Sample files, shipped in every package (Help > Copy Samples) |

`retro-core` and `retro-sdl` began as Edit Atari's and are maintained
separately here. The test programs in `crates/cbm/tests/data` were typed
into VICE and saved there: the `.txt` beside each is the keys typed.

## Licences

- The editor's source code is licensed under the GNU General Public License,
  version 3 or later (see `LICENSE`). It comes with no warranty: see the
  warning below.
- The menus and status bar use the system's interface font. When it can't
  be found, the built-in Noto Sans (© Google, SIL Open Font License 1.1, see
  `assets/fonts/ui/OFL.txt`) is used instead.
- The libraries built into the program (SDL2 and Rust crates) are under
  permissive licences (Zlib, MIT, Apache-2.0); they're listed in
  `apps/edit-cbm/THIRD_PARTY.txt`. Regenerate it with `tools/third_party.sh`
  after changing dependencies.
- All of these are shown in the editor under Help > Licensing.

## Warning

> [!WARNING]
> **Use at your own risk. There is no warranty.** You are responsible for
> your own files: **keep backups**. The authors are **not responsible for
> lost or damaged files, disk images or data** (see `LICENSE`, sections
> 15 and 16).

## Developed with AI

Edit CBM was developed with the help of AI. Much of its code, tests and
documentation was written by Claude (Anthropic's AI, used through Claude
Code) working with the author, Steve Norton, who set the goals, decided how
the program should behave, and tested it. The BASIC tokenizers and the
keyboard tables were checked against VICE and the machines' own ROMs. Each
commit that involved Claude says so in its message. As with any software,
read the licence and keep backups.
