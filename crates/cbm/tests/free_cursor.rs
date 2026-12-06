//! The free cursor: moving into empty space adds nothing until typing.

use cbm::{
    Cbm,
    model::{C64, VIC20},
};
use retro_core::{Document, EditAction, Editor, HideRule, Layout, Machine, Pos, WrapMode};

fn setup(model: &'static cbm::model::Model, lines: &[&[u8]]) -> (Editor, Layout, Cbm) {
    let m = Cbm::new(model);
    let doc = Document::from_lines(lines.iter().map(|l| l.to_vec()).collect(), true);
    let mut e = Editor::new(doc, WrapMode::Native, m.default_tab_stops());
    e.free_cursor = true;
    let layout = e.layout(&m, 80, 5);
    (e, layout, m)
}

fn press(e: &mut Editor, l: &Layout, m: &Cbm, a: EditAction, n: usize) {
    for _ in 0..n {
        e.apply(a, l, m, false);
    }
}

#[test]
fn moving_adds_nothing_and_typing_pads() {
    let (mut e, l, m) = setup(&C64, &[b"HELLO", b"", b"AB"]);
    e.doc.set_cursor(Pos { line: 0, col: 5 });
    press(&mut e, &l, &m, EditAction::MoveRight, 15);
    assert_eq!(e.free_offset(), (0, 15));
    assert_eq!(e.doc.line(0), b"HELLO");
    press(&mut e, &l, &m, EditAction::MoveDown, 2);
    assert_eq!(e.doc.cursor(), Pos { line: 2, col: 2 });
    assert_eq!(e.free_offset(), (0, 18));
    assert_eq!(e.doc.line_count(), 3);
    e.apply(EditAction::Insert(b'X'), &l, &m, false);
    assert_eq!(e.doc.line(2).len(), 21);
    assert_eq!(&e.doc.line(2)[..3], b"AB ");
    assert_eq!(e.doc.line(2)[20], b'X');
    e.undo(&l);
    assert_eq!(e.doc.line(2), b"AB");
}

#[test]
fn below_the_last_line_makes_blank_lines() {
    let (mut e, l, m) = setup(&C64, &[b"A"]);
    press(&mut e, &l, &m, EditAction::MoveDown, 3);
    assert_eq!(e.free_offset(), (3, 0));
    assert_eq!(e.doc.line_count(), 1);
    press(&mut e, &l, &m, EditAction::MoveRight, 4);
    e.apply(EditAction::Insert(b'Z'), &l, &m, false);
    assert_eq!(e.doc.line_count(), 4);
    assert_eq!(e.doc.line(3).len(), 5);
    assert_eq!(e.doc.cursor(), Pos { line: 3, col: 5 });
}

/// At the right edge Right goes to the first column of the next line, or
/// does nothing on the last line (it never jumps back to the text's end).
#[test]
fn right_edge_goes_to_the_next_line_or_stays() {
    for model in [&C64, &VIC20] {
        let (mut e, l, m) = setup(model, &[b"A", b"B"]);
        let edge = l.text_cols - 1;
        e.doc.set_cursor(Pos { line: 0, col: 1 });
        press(&mut e, &l, &m, EditAction::MoveRight, edge - 1);
        assert_eq!(e.free_offset(), (0, edge - 1));
        press(&mut e, &l, &m, EditAction::MoveRight, 1);
        assert_eq!(e.doc.cursor(), Pos { line: 1, col: 0 });
        assert_eq!(e.free_offset(), (0, 0));
        // The last line: Right at the edge changes nothing.
        e.doc.set_cursor(Pos { line: 1, col: 1 });
        press(&mut e, &l, &m, EditAction::MoveRight, edge + 5);
        assert_eq!(e.doc.cursor(), Pos { line: 1, col: 1 });
        assert_eq!(e.free_offset(), (0, edge - 1));
        // Left comes back along the empty space, then onto the text.
        press(&mut e, &l, &m, EditAction::MoveLeft, edge - 1);
        assert_eq!(e.free_offset(), (0, 0));
        assert_eq!(e.doc.cursor(), Pos { line: 1, col: 1 });
    }
}

#[test]
fn below_the_last_line_right_stops_at_the_edge() {
    let (mut e, l, m) = setup(&C64, &[b"A"]);
    press(&mut e, &l, &m, EditAction::MoveDown, 2);
    press(&mut e, &l, &m, EditAction::MoveRight, l.text_cols + 5);
    assert_eq!(e.free_offset(), (2, l.text_cols - 1));
}

/// Left from the start of a line goes to the right edge of the line above
/// (where Right leaves it), or to the end of its text if that fills the row.
#[test]
fn left_from_a_line_start_goes_to_the_right_edge_above() {
    let (mut e, l, m) = setup(&C64, &[b"A", b"B"]);
    e.doc.set_cursor(Pos { line: 1, col: 0 });
    press(&mut e, &l, &m, EditAction::MoveLeft, 1);
    assert_eq!(e.doc.cursor(), Pos { line: 0, col: 1 });
    assert_eq!(e.free_offset(), (0, l.text_cols - 2));
    // Right then Left comes back to the same place.
    press(&mut e, &l, &m, EditAction::MoveRight, 1);
    assert_eq!(e.doc.cursor(), Pos { line: 1, col: 0 });
    // The first line has nothing above it.
    e.doc.set_cursor(Pos { line: 0, col: 0 });
    press(&mut e, &l, &m, EditAction::MoveLeft, 1);
    assert_eq!(e.doc.cursor(), Pos { line: 0, col: 0 });
    assert_eq!(e.free_offset(), (0, 0));
    // A line above that fills its row has no space: its text's end.
    let full = vec![b'X'; l.text_cols - 1];
    e.doc = Document::from_lines(vec![full, b"B".to_vec()], true);
    e.doc.set_cursor(Pos { line: 1, col: 0 });
    press(&mut e, &l, &m, EditAction::MoveLeft, 1);
    assert_eq!(
        e.doc.cursor(),
        Pos {
            line: 0,
            col: l.text_cols - 1
        }
    );
    assert_eq!(e.free_offset(), (0, 0));
}

/// Below the last line, Left from a blank line's start goes up to the
/// right edge of the line above it.
#[test]
fn left_below_the_last_line() {
    let (mut e, l, m) = setup(&C64, &[b"A"]);
    press(&mut e, &l, &m, EditAction::MoveDown, 2);
    assert_eq!(e.free_offset(), (2, 0));
    press(&mut e, &l, &m, EditAction::MoveLeft, 1);
    assert_eq!(e.free_offset(), (1, l.text_cols - 1));
    press(&mut e, &l, &m, EditAction::MoveLeft, l.text_cols);
    assert_eq!(e.free_offset(), (0, l.text_cols - 2));
}

/// A line that already reaches the last column has no empty space to
/// enter: Right goes on to the next line.
#[test]
fn a_full_line_goes_on_to_the_next() {
    let (mut e, l, m) = setup(&C64, &[b"A", b"B"]);
    let full = vec![b'X'; l.text_cols - 1];
    e.doc = Document::from_lines(vec![full, b"B".to_vec()], true);
    e.doc.set_cursor(Pos {
        line: 0,
        col: l.text_cols - 1,
    });
    press(&mut e, &l, &m, EditAction::MoveRight, 1);
    assert_eq!(e.doc.cursor(), Pos { line: 1, col: 0 });
}

#[test]
fn click_and_backspace() {
    let (mut e, l, m) = setup(&C64, &[b"AB"]);
    let x = l.text_cols.min(12);
    e.click_screen(&l, 0, x - 2, false);
    assert_eq!(e.free_offset(), (0, x - 4));
    press(&mut e, &l, &m, EditAction::Backspace, 3);
    assert_eq!(e.free_offset(), (0, x - 7));
    assert_eq!(e.doc.line(0), b"AB");
    e.free_cursor = false;
    e.click_screen(&l, 0, 10, false);
    assert_eq!(e.free_offset(), (0, 0));
}

/// Hidden codes take no room on screen, but the padding still lands after
/// the line's last byte.
#[test]
fn hidden_codes_do_not_count_in_the_pad() {
    let (mut e, mut l, m) = setup(&C64, &[&[0x1C, b'A', 0x1E, b'B']]);
    l.hide = Some(HideRule::for_machine(&m));
    e.doc.set_cursor(Pos { line: 0, col: 4 });
    press(&mut e, &l, &m, EditAction::MoveRight, 3);
    assert_eq!(e.free_offset(), (0, 3));
    e.apply(EditAction::Insert(b'X'), &l, &m, false);
    assert_eq!(
        e.doc.line(0),
        [0x1C, b'A', 0x1E, b'B', 0x20, 0x20, 0x20, b'X']
    );
}

#[test]
fn off_means_clamped() {
    let (mut e, l, m) = setup(&C64, &[b"AB"]);
    e.free_cursor = false;
    press(&mut e, &l, &m, EditAction::MoveRight, 5);
    assert_eq!(e.free_offset(), (0, 0));
}
