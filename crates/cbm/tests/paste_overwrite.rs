//! Paste honours insert/overwrite mode.

use cbm::{Cbm, model::C64};
use retro_core::{Document, Editor, Machine, Pos, WrapMode};

fn setup(lines: &[&[u8]], overwrite: bool) -> (Editor, retro_core::Layout) {
    let m = Cbm::new(&C64);
    let doc = Document::from_lines(lines.iter().map(|l| l.to_vec()).collect(), true);
    let mut e = Editor::new(doc, WrapMode::Native, m.default_tab_stops());
    e.doc.overwrite = overwrite;
    let layout = e.layout(&m, 80, 5);
    (e, layout)
}

fn clip(lines: &[&[u8]]) -> Vec<Vec<u8>> {
    lines.iter().map(|l| l.to_vec()).collect()
}

#[test]
fn insert_mode_pushes_text_over() {
    let (mut e, l) = setup(&[b"ABCDEF"], false);
    e.doc.set_cursor(Pos { line: 0, col: 2 });
    e.paste(&clip(&[b"xy"]), &l);
    assert_eq!(e.doc.line(0), b"ABxyCDEF");
}

#[test]
fn overwrite_replaces_from_the_cursor() {
    let (mut e, l) = setup(&[b"ABCDEF"], true);
    e.doc.set_cursor(Pos { line: 0, col: 2 });
    e.paste(&clip(&[b"xy"]), &l);
    assert_eq!(e.doc.line(0), b"ABxyEF");
    assert_eq!(e.doc.cursor(), Pos { line: 0, col: 4 });
    e.undo(&l);
    assert_eq!(e.doc.line(0), b"ABCDEF");
}

#[test]
fn overwrite_past_the_end_extends() {
    let (mut e, l) = setup(&[b"ABCD"], true);
    e.doc.set_cursor(Pos { line: 0, col: 3 });
    e.paste(&clip(&[b"xyz"]), &l);
    assert_eq!(e.doc.line(0), b"ABCxyz");
}

#[test]
fn overwrite_multiline_overwrites_first_inserts_rest() {
    let (mut e, l) = setup(&[b"ABCDEF", b"GHI"], true);
    e.doc.set_cursor(Pos { line: 0, col: 2 });
    e.paste(&clip(&[b"xy", b"12", b"pq"]), &l);
    assert_eq!(e.doc.line_count(), 4);
    assert_eq!(e.doc.line(0), b"ABxy");
    assert_eq!(e.doc.line(1), b"12");
    assert_eq!(e.doc.line(2), b"pqEF");
    assert_eq!(e.doc.line(3), b"GHI");
}

#[test]
fn selection_is_replaced_in_either_mode() {
    let (mut e, l) = setup(&[b"ABCDEF"], true);
    e.select_range(Pos { line: 0, col: 1 }, Pos { line: 0, col: 3 }, &l);
    e.paste(&clip(&[b"xyz"]), &l);
    assert_eq!(e.doc.line(0), b"AxyzDEF");
}
