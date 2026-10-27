//! Threads (T6.3, the helical row; the ruling on cad-core-014): a journal or
//! a bore carries its thread as a nominal, `expose … :thread Tr16x4`, the
//! pitch and the major diameter read from the designation, the geometry a
//! plain cylinder at the major diameter (the helix is not modelled, Law 8).
//! Checked before anything is built: a designation of neither form, a pitch
//! of 0, a thread on a kind that is not turned, or at another diameter than
//! the nominal, refused; a threaded journal in a bore threaded alike mates
//! as a helical joint, and threads that differ are refused naming both
//! (C0087).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)] // AGENTS rule 7: test code

use cad_board::api::assembly::{MateId, Mating, PartInterface, Thread};
use cad_board::api::core::Ops;
use cad_vocab::api::{
    check::{Offers, Parts, Report, check, check_assembly},
    lexicon::Lexicon,
};

fn lexicon() -> Lexicon {
    Lexicon::base().expect("lexicon")
}

/// A rod turned Ø16 × 100 about x, its span exposed as `tail` says.
fn rod(tail: &str) -> Report {
    check(
        &format!(
            "xy sketch profile :at 0 mm
  origin Ø16 mm shoulder :as end-1
  100 mm journal :as span
  Ø0 mm shoulder :as end-2
  origin line :as axis
end-sketch
profile revolve :about x :as rod
rod.span face-of expose {tail} :as screw
"
        ),
        &lexicon(),
    )
}

fn messages(r: &Report) -> Vec<String> {
    r.problems().iter().map(|p| p.kind.message()).collect()
}

/// A journal threaded Tr16x4 at its Ø16 nominal: offered with its thread,
/// the pitch 4 and the major diameter 16 read from the designation; ISO
/// metric with a fine pitch alike.
#[test]
fn a_journal_carries_its_thread_as_a_nominal() {
    for (t, pitch) in [("Tr16x4", 4.0), ("M16x1.5", 1.5)] {
        let r = rod(&format!(":kind journal :nominal Ø16 mm :thread {t}"));
        assert!(r.is_clean(), "{t}: {:?}", r.problems());
        let offers = r.offers();
        let thread = offers[0].thread.unwrap();
        assert_eq!(
            (
                thread.designation().as_str(),
                thread.pitch(),
                thread.major()
            ),
            (t, pitch, 16.0)
        );
    }
    let r = rod(":kind journal :nominal Ø16 mm");
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(r.offers()[0].thread, None);
}

/// Red: a designation of neither form, or with a pitch of 0, is refused
/// naming the two forms; a thread at another diameter than the nominal, on
/// a kind not turned, or on a tbd part, is refused.
#[test]
fn a_thread_that_is_not_one_or_not_the_interfaces_is_refused() {
    for (t, why) in [
        ("UNC16x4", "ISO metric (`M`) or trapezoidal (`Tr`)"),
        ("Tr16", "`x` between them"),
        ("Tr16x0", "its pitch is more than 0"),
    ] {
        let r = rod(&format!(":kind journal :nominal Ø16 mm :thread {t}"));
        let m = messages(&r);
        assert!(
            m.iter().any(|m| m.contains("`M<major>x<pitch>`")
                && m.contains("`Tr<major>x<pitch>`")
                && m.contains(&format!("found `{t}`"))
                && m.contains(why)),
            "{t}: {m:?}"
        );
    }
    let m = messages(&rod(":kind journal :nominal Ø20 mm :thread Tr16x4"));
    assert!(
        m.iter()
            .any(|m| m.contains("its major diameter is Ø16, and the interface's nominal Ø20")),
        "{m:?}"
    );
    let on_a_face = messages(&rod(":kind face :thread Tr16x4"));
    assert!(
        on_a_face.iter().any(|x| x == "`expose` takes no `:thread`"),
        "{on_a_face:?}"
    );
    let r = check(
        "tbd part :as screw :envelope Ø16 mm 100 mm
screw expose :kind journal :nominal Ø16 mm :thread Tr16x4 :as span
",
        &lexicon(),
    );
    // a tbd part takes the slots a made site does (cad-core-023 S1): its
    // thread is offered, held to its mate's as a made journal's is
    assert!(r.is_clean(), "{:?}", r.problems());
    assert!(r.offers()[0].thread.is_some(), "{:?}", r.offers());
}

/// What a threaded screw and a nut offer, as their own files would.
fn offers(nut: &str) -> Offers {
    let threaded = |name: &str, kind, t: &str| PartInterface {
        name: name.to_owned(),
        kind,
        nominal: Some(16.0),
        fit: None,
        thread: Some(Thread::parse(t).unwrap()),
        layout: None,
        geometry: None,
    };
    let mut o = Offers::new();
    o.insert(
        "screw.cad".to_owned(),
        vec![threaded(
            "screw",
            cad_board::api::assembly::InterfaceKind::Journal,
            "Tr16x4",
        )],
    );
    o.insert(
        "nut.cad".to_owned(),
        vec![threaded(
            "nut",
            cad_board::api::assembly::InterfaceKind::Bore,
            nut,
        )],
    );
    o
}

fn on_the_screw(nut: &str) -> Report {
    check_assembly(
        "part \"screw.cad\" :as screw
part \"nut.cad\" :as nut
screw instance :as screw-1
nut instance :as nut-1
screw-1 ground
nut-1 interface nut screw-1 interface screw mate :as on-the-screw
",
        &lexicon(),
        &Parts::new(),
        &offers(nut),
    )
}

/// The helical row: a Tr16x4 nut on a Tr16x4 screw mates as a threaded
/// journal in a threaded bore, a helical joint; red, an M16x2 nut on it is
/// refused at check (C0087), both threads named.
#[test]
fn a_nut_mates_on_a_screw_of_its_thread_and_is_refused_on_another() {
    let r = on_the_screw("Tr16x4");
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let m = b.get(b.iter::<MateId>()[0]).unwrap();
    assert_eq!(m.mating(), Mating::Threaded);
    assert_eq!(m.thread().map(Thread::pitch), Some(4.0));
    let other = on_the_screw("M16x2");
    let [p] = other.problems() else {
        panic!("{:?}", other.problems());
    };
    assert_eq!(p.kind.code(), "C0087");
    assert!(
        p.kind
            .message()
            .contains("a Tr16x4 thread does not run in a M16x2 one"),
        "{}",
        p.kind.message()
    );
}

/// cad-core-017 F5: a thread's callout in a part's own view, or in a
/// section of it, is refused at check, saying why: the callout is an
/// assembly view's, on an instance's threaded interface (T6.6); a part's
/// view dimensions the faces it draws, and draws no designation (a Law 8
/// row, proposed).
#[test]
fn a_thread_callout_in_a_parts_own_view_is_refused_saying_why() {
    let part = "xy sketch profile :at 0 mm
  origin Ø16 mm shoulder :as start
  100 mm journal :as span
  Ø0 mm shoulder :as end
  origin line :as axis
end-sketch
profile revolve :about x :as screw
screw.span face-of expose :kind journal :nominal Ø16 mm :thread Tr16x4 :as thread
sheet :size A4 :as drawing
screw drawing views :from front top right :scale 1:1 :at 80 mm 120 mm :as screw-views
";
    for tail in [
        "thread screw-views front-of dimension :kind thread :as callout",
        "screw.span face-of screw-views front-of dimension :kind thread :as callout",
    ] {
        let r = check(&format!("{part}{tail}\n"), &Lexicon::base().unwrap());
        let messages: Vec<String> = r.problems().iter().map(|p| p.kind.message()).collect();
        assert!(
            messages
                .iter()
                .any(|m| m.contains("`callout`") && m.contains("in a view of the assembly")),
            "{tail}: {messages:?}"
        );
        assert!(r.board().dimensions().is_empty(), "{tail}");
    }
}
