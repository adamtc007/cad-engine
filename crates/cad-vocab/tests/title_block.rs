//! A sheet's title block (T3.0, cad-ref-007 ruling 5): `sheet` takes
//! `:title`, `:number` and `:drawn-by` as quoted text, each optional and
//! blank where not given. Text is a named value only, and closes on its line.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::shadow_unrelated,
    clippy::as_conversions
)] // AGENTS rule 7: test code

use cad_vocab::api::{check::check, lexicon::Lexicon};

fn codes(src: &str) -> Vec<&'static str> {
    check(src, &Lexicon::base().expect("lexicon"))
        .problems()
        .iter()
        .map(|p| p.kind.code())
        .collect()
}

#[test]
fn a_sheets_texts_are_on_the_board_and_blank_where_not_given() {
    let lex = Lexicon::base().expect("lexicon");
    let r = check(
        "sheet :size A4 :title \"Spindle housing\" :number \"SH-001\" :as a\nsheet :size A4 :drawn-by \"AT\" :as b\nsheet :size A4 :as c\n",
        &lex,
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let ids = r.board().sheets();
    let block = |i: usize| {
        r.board()
            .sheet(ids[i])
            .expect("sheet")
            .title_block()
            .clone()
    };
    let (a, b, c) = (block(0), block(1), block(2));
    assert_eq!(a.title.as_deref(), Some("Spindle housing"));
    assert_eq!(a.number.as_deref(), Some("SH-001"));
    assert_eq!(a.drawn_by, None);
    assert_eq!(b.drawn_by.as_deref(), Some("AT"));
    assert_eq!((b.title, b.number), (None, None));
    assert_eq!((c.title, c.number, c.drawn_by), (None, None, None));
}

#[test]
fn text_is_a_named_value_of_its_own_type() {
    // a length where text is wanted, text where a length is, a word, no value
    assert_eq!(codes("sheet :size A4 :title 5 mm :as d\n"), ["C0010"]);
    assert_eq!(codes("sheet :size A4 :title :as d\n"), ["C0010"]);
    assert_eq!(codes("sheet :size \"A4\" :as d\n"), ["C0010"]);
    // text with no key, and text that does not close
    assert_eq!(codes("\"loose\"\n"), ["C0060"]);
    let open = codes("sheet :size A4 :title \"open\n");
    assert!(
        open.contains(&"C0059") && open.contains(&"C0010"),
        "{open:?}"
    );
    // a name is not text: `:as` takes a word
    let named = codes("sheet :size A4 :as \"d\"\n");
    assert!(
        named.contains(&"C0010") && named.contains(&"C0060"),
        "{named:?}"
    );
}
