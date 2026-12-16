//! The app, part 1 (T8.8, cad-core-051; the owner's ruling of 2026-12-02,
//! "the app"): a brief's boxes drawn, from the brief alone with no kernel,
//! one SVG sheet per state and alternative, in three views laid out as a
//! drawing office would. Every box is outlined in each view at its place
//! and size, and named; the external envelope is outlined with its three
//! sizes; a connection that does not close is marked with its gap; a limit
//! not met is marked on the size it limits; one scale per sheet, shown; the
//! same input gives the same bytes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{brief::sheet::sheets, check::check, lexicon::Lexicon};

/// Three boxes: a hull, a float clamped beside it, and a deck on the hull
/// that the brace says should stand on the float, which it does not: the
/// brace does not close, by 0, -500 and 50 mm. The width is not met.
const THREE: &str = "define  boat :kind product
define  boat.hull  :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.float :kind part :envelope 3000 mm 400 mm 400 mm
define  boat.deck  :kind part :envelope 1000 mm 1400 mm 100 mm
connect boat.float :to boat.hull :as clamp :on back :from front
connect boat.deck :to boat.hull :as step :on top :from bottom :at 0 mm 200 mm
connect boat.deck :to boat.float :as brace :on top :from bottom
limit   boat.external-envelope.width :at-most 1200 mm
";

fn drawn(brief: &str) -> Vec<(String, String)> {
    let r = check(brief, &Lexicon::base().expect("lexicon"));
    assert!(r.problems().is_empty(), "{:?}", r.problems());
    sheets(r.concept().expect("a brief"))
}

/// The part of the sheet that is one view: from its group's opening to its
/// close.
fn view<'a>(svg: &'a str, name: &str) -> &'a str {
    let open = format!("<g data-view=\"{name}\"");
    let start = svg
        .find(&open)
        .unwrap_or_else(|| panic!("no view {name}:\n{svg}"));
    let rest = &svg[start..];
    &rest[..rest.find("</g>").expect("the view's group closes")]
}

/// A box drawn in a view, in the brief's own mm: the view's group carries
/// the scale, so a rectangle's figures are the box's.
fn rect(path: &str, x: f64, y: f64, w: f64, h: f64) -> String {
    format!("<rect data-box=\"{path}\" x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\"")
}

#[test]
fn a_brief_of_three_boxes_is_drawn_in_three_views_with_its_envelope_and_its_gap() {
    let got = drawn(THREE);
    assert_eq!(
        got.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        ["every-state"]
    );
    let svg = &got[0].1;
    assert!(
        svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
        "{svg}"
    );
    assert!(svg.trim_end().ends_with("</svg>"), "{svg}");

    // boxes: hull x 0..4000 y 0..1000 z 0..500; float x 500..3500
    // y 1000..1400 z 50..450; deck x 1500..2500 y 0..1400 z 500..600.
    // From above, x across the sheet and y up it (the front at the bottom);
    // from the side (the front), x across and z up; from the end (the
    // right), y across and z up. Up the sheet is the figure negated.
    let boxes: [(&str, [f64; 3], [f64; 3]); 3] = [
        ("boat.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 500.0]),
        ("boat.float", [500.0, 1000.0, 50.0], [3500.0, 1400.0, 450.0]),
        ("boat.deck", [1500.0, 0.0, 500.0], [2500.0, 1400.0, 600.0]),
    ];
    let (above, side, end) = (
        view(svg, "from above"),
        view(svg, "from the side"),
        view(svg, "from the end"),
    );
    for (p, [x0, y0, z0], [x1, y1, z1]) in boxes {
        let want = rect(p, x0, -y1, x1 - x0, y1 - y0);
        assert!(above.contains(&want), "{want}\n{above}");
        let want = rect(p, x0, -z1, x1 - x0, z1 - z0);
        assert!(side.contains(&want), "{want}\n{side}");
        let want = rect(p, y0, -z1, y1 - y0, z1 - z0);
        assert!(end.contains(&want), "{want}\n{end}");
        // named, in the parts list
        assert!(svg.contains(&format!(">{p}<")), "{p}\n{svg}");
    }

    // the external envelope, outlined in each view, and its three sizes
    for v in [above, side, end] {
        assert!(v.contains("data-envelope"), "{v}");
    }
    assert!(
        svg.contains("data-size=\"length\">length 4000 mm<"),
        "{svg}"
    );
    assert!(svg.contains("data-size=\"height\">height 600 mm<"), "{svg}");
    // the limit not met is marked on the size it limits
    assert!(
        svg.contains(
            "data-size=\"width\" data-limit=\"not met\">width 1400 mm: limit not met, by 200 mm<"
        ),
        "{svg}"
    );

    // the brace does not close: marked in each view, from where the deck
    // should stand on the float to where it stands, and noted with its gap
    for v in [above, side, end] {
        assert!(v.contains("data-gap=\"boat.brace\""), "{v}");
    }
    assert!(
        above.contains(
            "<line data-gap=\"boat.brace\" x1=\"2000\" y1=\"-1200\" x2=\"2000\" y2=\"-700\""
        ),
        "{above}"
    );
    assert!(
        side.contains(
            "<line data-gap=\"boat.brace\" x1=\"2000\" y1=\"-450\" x2=\"2000\" y2=\"-500\""
        ),
        "{side}"
    );
    assert!(
        svg.contains(">gap 1  boat.brace does not close: by 0 mm -500 mm 50 mm, 502.5 mm apart<"),
        "{svg}"
    );

    // one scale, shown
    assert_eq!(svg.matches("scale 1:").count(), 1, "{svg}");
    let scale = &svg[svg.find("scale 1:").unwrap()..];
    let d: String = scale["scale 1:".len()..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let s = 1.0 / d.parse::<f64>().unwrap();
    assert!(
        svg.contains(&format!("scale({s})")),
        "the views are drawn at the scale shown\n{svg}"
    );

    // the same input, the same bytes
    assert_eq!(drawn(THREE), got);
}

/// One sheet per state and alternative, named for them.
#[test]
fn each_state_and_alternative_has_its_own_sheet() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/proa/proa-brief.cad");
    let source = std::fs::read_to_string(path).expect("examples/proa/proa-brief.cad");
    let got = drawn(&source);
    let names: Vec<&str> = got.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        [
            "sailing--one-piece",
            "sailing--twin-jointed",
            "folding--one-piece",
            "folding--twin-jointed",
            "folded--one-piece",
            "folded--twin-jointed",
        ]
    );
    let (_, folded) = &got[5];
    assert!(
        folded.contains("data-size=\"width\" data-limit=\"met\">width 2550 mm: limit met<"),
        "{folded}"
    );
    assert!(
        folded.contains("data-gap=\"proa.ama-side-sockets\""),
        "{folded}"
    );
}

/// A sheet's notes are wrapped to the sheet (cad-core-059; the app's test
/// of 2026-12-03, point 3): at the notes' size a character is taken as
/// 0.6 of it wide, and no line runs past the margin; a part is named once
/// in its note.
#[test]
fn the_notes_are_kept_on_the_sheet_and_name_a_part_once() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/toolroom-lathe-brief.cad");
    let source = std::fs::read_to_string(path).expect("tests/toolroom-lathe-brief.cad");
    let got = drawn(&source);
    assert_eq!(got.len(), 10);
    for (name, svg) in &got {
        let width: f64 = svg["<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"".len()..]
            .split("mm\"")
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let notes = &svg[svg.find(">notes</text>").expect("notes")..];
        let lines: Vec<&str> = notes
            .split("<text ")
            .skip(1)
            .map(|t| &t[t.find('>').unwrap() + 1..t.find("</text>").unwrap()])
            .collect();
        assert!(lines.len() > 1, "{name}");
        for (t, at) in notes.split("<text ").skip(1).zip(&lines) {
            let x: f64 = t["x=\"".len()..]
                .split('"')
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let right = x + f64::from(u32::try_from(at.chars().count()).unwrap()) * 3.0 * 0.6;
            assert!(
                right <= width - 20.0,
                "{name}: runs to {right} of {width}: {at}"
            );
        }
        let spindle: Vec<&&str> = lines
            .iter()
            .filter(|l| l.contains("headstock.main-spindle"))
            .collect();
        for l in spindle {
            assert_eq!(
                l.matches("headstock.main-spindle").count(),
                1,
                "{name}: {l}"
            );
        }
    }
    let milling = &got
        .iter()
        .find(|(n, _)| n == "milling--single-tilt")
        .expect("milling, single-tilt")
        .1;
    assert!(
        milling.contains(
            ">not drawn  toolroom-lathe.headstock.main-spindle: has a `?` in its envelope<"
        ),
        "{milling}"
    );
}

/// A connection that says its envelope (cad-core-060) is drawn as a box of
/// its own, marked as a connection, in each view and in the parts list; the
/// envelope outlined and dimensioned counts it, and a limit is marked on it.
#[test]
fn a_connection_s_box_is_drawn_and_counted_in_the_envelope() {
    let brief = "define  boat :kind product
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.deck :kind part :envelope 1000 mm 600 mm 100 mm
connect boat.deck :to boat.hull :as plinth :on top :from bottom :at 500 mm 0 mm :envelope 400 mm 200 mm 150 mm
limit   boat.external-envelope.height :at-most 700 mm
";
    let got = drawn(brief);
    let svg = &got[0].1;
    let (above, side, end) = (
        view(svg, "from above"),
        view(svg, "from the side"),
        view(svg, "from the end"),
    );
    // the plinth: x 2300..2700 y 400..600 z 500..650
    let mark = |r: String| format!("{r} data-connection=\"\"/>");
    let want = mark(rect("boat.plinth", 2300.0, -600.0, 400.0, 200.0));
    assert!(above.contains(&want), "{want}\n{above}");
    let want = mark(rect("boat.plinth", 2300.0, -650.0, 400.0, 150.0));
    assert!(side.contains(&want), "{want}\n{side}");
    let want = mark(rect("boat.plinth", 400.0, -650.0, 200.0, 150.0));
    assert!(end.contains(&want), "{want}\n{end}");
    // the deck on its far face
    let want = format!("{}/>", rect("boat.deck", 2000.0, -750.0, 1000.0, 100.0));
    assert!(side.contains(&want), "{want}\n{side}");
    // in the parts list, as it stands
    assert!(
        svg.contains(">boat.plinth</tspan><tspan x=\"120\">400 × 200 × 150</tspan>"),
        "{svg}"
    );
    // counted in the envelope, and the limit marked on it
    assert!(
        svg.contains(
            "data-size=\"height\" data-limit=\"not met\">height 750 mm: limit not met, by 50 mm<"
        ),
        "{svg}"
    );
}

/// A sheet's notes carry what the brief requires in that state, each with
/// its verdict, as they carry the limits (cad-core-066): one that needs
/// loads reads not yet testable, never met.
#[test]
fn a_sheet_s_notes_carry_the_requirements() {
    let got = drawn(&format!(
        "{THREE}require boat.hull :needs loads :says \"the bottom takes the ground\"\n"
    ));
    let svg = &got[0].1;
    assert!(
        svg.contains(
            ">require boat.hull :needs loads :says &quot;the bottom takes the ground&quot;: not yet testable: needs loads</text>"
        ),
        "{svg}"
    );
}

/// A stated interface is drawn on its host whatever is behind it
/// (cad-core-068): the flange of a drive not yet designed (`? ? ?`) is drawn
/// on the hull's underside, marked as a connection, and the drive is a note,
/// not drawn, its size not known.
#[test]
fn an_interface_is_drawn_on_its_host_while_the_part_behind_it_is_not() {
    let brief = "define  boat :kind product
define  boat.hull  :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.drive :kind part :envelope ? ? ?
connect boat.drive :to boat.hull :as flange :on bottom :from top :at 1000 mm 0 mm :envelope 300 mm 300 mm 50 mm
";
    let got = drawn(brief);
    let svg = &got[0].1;
    // the flange: x 2850..3150 y 350..650 z -50..0
    let mark = |r: String| format!("{r} data-connection=\"\"/>");
    let want = mark(rect("boat.flange", 2850.0, -650.0, 300.0, 300.0));
    let above = view(svg, "from above");
    assert!(above.contains(&want), "{want}\n{above}");
    let want = mark(rect("boat.flange", 2850.0, 0.0, 300.0, 50.0));
    let side = view(svg, "from the side");
    assert!(side.contains(&want), "{want}\n{side}");
    assert!(
        svg.contains(">not drawn  boat.drive: has a `?` in its envelope<"),
        "{svg}"
    );
    assert!(!svg.contains("data-box=\"boat.drive\""), "{svg}");
}
