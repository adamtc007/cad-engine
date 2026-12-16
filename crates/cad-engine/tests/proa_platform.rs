//! The proa's platform (T8.7, cad-core-041; EOP-VS-PROA-001 2, 3, 4, 4.1,
//! 4.2): the hull body, its pods and the ama as envelopes; two beams, each two
//! tbd halves joined by the drawn fold joint and seated at each end in a drawn
//! beam socket; two saddle pads; and, sailing, two crossed stays. Three
//! states of one design (`examples/proa/platform.cad`): sailing, folding (the
//! fold's middle station) and folded. Each test is one of the eight
//! measurements the prompt asks for, stated as the figure the facts give;
//! where the brief gives or implies another figure, the test names the
//! difference. A figure that is this file's own arithmetic and not a kernel
//! or board fact says so (V&S Q13: a statement only a test can check).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use cad_engine::api::{
    build::build_file,
    outcome::{AssemblyFacts, InstanceFacts, Outcome, Status, Verdict, VerdictFacts},
};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// The platform, built once for the file's tests.
fn platform() -> &'static Outcome {
    static BUILT: OnceLock<Outcome> = OnceLock::new();
    BUILT.get_or_init(|| {
        build_file(
            &examples().join("proa/platform.cad"),
            Path::new("target/proa-platform/platform"),
        )
    })
}

/// The states the platform is written in, in order.
const STATES: [&str; 3] = ["sailing", "folding", "folded"];

/// A state: built (partial: its envelopes are tbd), no failure, every mate
/// placed, verified or waiting on a tbd part, and nothing interfering.
fn state(o: &Outcome, name: &str) -> Outcome {
    let names: Vec<&str> = o.variants().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, STATES, "the platform's states");
    let (_, v) = o.variants().iter().find(|(n, _)| n == name).unwrap();
    standing(v, name);
    v.clone()
}

fn standing(v: &Outcome, name: &str) {
    assert_eq!(v.status(), Status::Partial, "{name}: {:?}", v.failures());
    assert!(v.failures().is_empty(), "{name}: {:?}", v.failures());
    let a = v.assembly().unwrap();
    for m in &a.mates {
        assert!(
            ["solved", "consistent", "pending"].contains(&m.state),
            "{name}: {m:?}"
        );
        // what the board could not check waits on a tbd part, and only that
        if m.state == "pending" {
            assert!(
                m.ends.iter().any(|e| tbd(v, e.split('.').next().unwrap())),
                "{name}: {m:?}"
            );
        }
    }
    let clashes: Vec<_> = a.interference.iter().filter(|i| i.interferes).collect();
    assert!(clashes.is_empty(), "{name}: {clashes:?}");
}

fn tbd(v: &Outcome, instance: &str) -> bool {
    v.instances()
        .iter()
        .find(|i| i.name == instance)
        .is_some_and(|i| i.tbd)
}

fn assembly(v: &Outcome) -> &AssemblyFacts {
    v.assembly().unwrap()
}

fn instance<'a>(v: &'a Outcome, name: &str) -> &'a InstanceFacts {
    v.instances().iter().find(|i| i.name == name).unwrap()
}

/// The box an instance fills in the platform's frame: least and greatest.
fn bounds(v: &Outcome, name: &str) -> ([f64; 3], [f64; 3]) {
    let b = instance(v, name).bbox.unwrap();
    (b.min, b.max)
}

/// The platform's extent across (y), every instance's box.
fn across(v: &Outcome) -> (f64, f64) {
    let lo = v
        .instances()
        .iter()
        .map(|i| i.bbox.unwrap().min[1])
        .fold(f64::INFINITY, f64::min);
    let hi = v
        .instances()
        .iter()
        .map(|i| i.bbox.unwrap().max[1])
        .fold(f64::NEG_INFINITY, f64::max);
    (lo, hi)
}

/// The verdict the brief's statement (`proa-brief.cad`, T8.10) has in a
/// state, as the build gives it.
fn verdict<'a>(o: &'a Outcome, statement: &str, state: &str) -> &'a VerdictFacts {
    o.brief()
        .iter()
        .find(|v| v.statement == statement && v.state.as_deref() == Some(state))
        .unwrap()
}

fn near(a: f64, b: f64, why: &str) {
    assert!((a - b).abs() < 1e-3, "{why}: {a} against {b}");
}

/// Every `let` of the proa's three sizes files, by name, in mm or deg.
fn lets() -> HashMap<String, f64> {
    let mut out = HashMap::new();
    for f in ["fold-sizes.cad", "socket-sizes.cad", "platform-sizes.cad"] {
        let text = std::fs::read_to_string(examples().join("proa").join(f)).unwrap();
        for line in text.lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            if w.first() == Some(&"let") {
                let v = w[2].trim_start_matches('Ø');
                if let Ok(x) = v.parse::<f64>() {
                    out.insert(w[1].to_owned(), x);
                }
            }
        }
    }
    out
}

// ---- 1. Sailing: from the hull body's lee side to the ama's outer side

/// The brief's limit (2): at least 5.0 m, stated in `proa-brief.cad` as
/// the sailing span from the main hull's front to the ama's back, and read
/// by the board between the boxes of what realises the two (cad-core-058).
/// 4974, 26 short: the folded ama is placed by the brief's 300 under the pod
/// (Q16), and the beam as drawn moves the ama 3224 between its states (its
/// two halves of 1740, the socket's 80 and the joint's 200 fold offset),
/// where the brief's budget (4.1) needs 3250.
#[test]
fn sailing_the_lee_side_to_the_ama_outer_side_is_4974_26_short_of_5000() {
    let limit = verdict(
        platform(),
        "limit proa.sailing-span :at-least 5000 mm :when sailing",
        "sailing",
    );
    assert_eq!(limit.verdict, Verdict::NotMet, "{limit:?}");
    near(limit.figure.unwrap(), 4974.0, "the board's figure");
    near(limit.by.unwrap(), 26.0, "the board's shortfall");
    let v = state(platform(), "sailing");
    let (hull, _) = bounds(&v, "hull-1");
    let (_, ama) = bounds(&v, "ama-1");
    let width = ama[1] - hull[1];
    near(
        width,
        4974.0,
        "the hull body's lee side to the ama's outer side",
    );
    near(width - 5000.0, -26.0, "against the brief's 5000");
}

// ---- 2. Sailing: overall width, the lee pod included

#[test]
fn sailing_overall_width_with_the_lee_pod_is_5774() {
    let v = state(platform(), "sailing");
    let (lo, hi) = across(&v);
    let (lee, _) = bounds(&v, "lee-pod-1");
    near(lo, lee[1], "the lee pod is the platform's lee extreme");
    near(hi - lo, 5774.0, "overall width, sailing");
    // the brief: 5.0 m, the lee pod additional (2): 5800 at its figures
    near(
        hi - lo - 5800.0,
        -26.0,
        "against 5000 and the lee pod's 800",
    );
}

// ---- 7. Sailing: each stay's length

/// The stay is a bar of the wire's size, run lug face to lug face in plan and
/// falling 200; the kernel's volume gives its run (less the block at its hull
/// end), its box the fall. Both its ends are on their lugs' faces: the first
/// mate places it, the second is verified where the lugs stand, and the
/// kernel finds each end touching. The brief (4.2) assumes about 5.1 m,
/// hull-side socket to ama-side socket.
#[test]
fn sailing_each_stay_runs_4855_3_lug_to_lug_and_5045_2_socket_to_socket() {
    let v = state(platform(), "sailing");
    let l = lets();
    let a = assembly(&v);
    for (stay, hull_lug, ama_lug) in [
        ("stay-1", "inboard-lug-a", "outboard-lug-b"),
        ("stay-2", "inboard-lug-b", "outboard-lug-a"),
    ] {
        for (end, lug) in [("on-hull-lug", hull_lug), ("on-ama-lug", ama_lug)] {
            let m = a
                .mates
                .iter()
                .find(|m| m.name == format!("{stay}-{end}"))
                .unwrap();
            assert_ne!(m.state, "pending", "{m:?}");
            let touch = a
                .interference
                .iter()
                .find(|i| (i.a == stay && i.b == lug) || (i.a == lug && i.b == stay))
                .unwrap();
            assert!(touch.touching && !touch.interferes, "{touch:?}");
        }
        let second = a
            .mates
            .iter()
            .find(|m| m.name == format!("{stay}-on-ama-lug"))
            .unwrap();
        assert_eq!(second.state, "consistent", "verified, not placed by");
        let wire = l["wire-size"];
        let eye = l["stay-eye-long"] * wire * wire;
        let run = (instance(&v, stay).volume.unwrap() - eye) / (wire * wire);
        let (lo, hi) = bounds(&v, stay);
        let fall = hi[2] - lo[2] - wire;
        near(run, l["stay-run"], "its run in plan, lug face to lug face");
        near(fall, 200.0, "its fall, the sockets' heights");
        let length = run.hypot(fall);
        near(length, 4855.3287, "lug face to lug face");
        // socket axis to socket axis, the brief's measure: the run and the
        // lugs' faces 95 out from each axis, along the stay
        let axes = (run + 2.0 * l["lug-out"]).hypot(fall);
        near(axes, 5045.1735, "socket to socket");
        near(axes - 5100.0, -54.8265, "against the brief's about 5.1 m");
    }
}

// ---- 8. Sailing: can the ama move fore and aft, with the stays and without

/// What the board says: each seated plug turns about its vertical axis
/// (four turns, the parallelogram's joints) and each joint is locked; the ama
/// is tbd, its mates pending, so the board cannot close the loop and cannot
/// say whether the ama moves. The answer is this file's arithmetic on the
/// drawn positions: with the lock pins in each beam is one link, so hull,
/// beam, ama, beam is a four-bar parallelogram: one freedom, the ama swinging
/// fore and aft on the beams with both beams' lengths kept. A stay is a fixed
/// length between a hull-side lug and an ama-side lug: the swing changes
/// both, so either stay alone takes the freedom out (the crossed pair, one
/// working on each tack, is one more than that).
#[test]
fn sailing_the_ama_swings_fore_and_aft_without_the_stays_and_not_with_them() {
    let v = state(platform(), "sailing");
    let a = assembly(&v);
    for plug in [
        "inboard-plug-a",
        "outboard-plug-a",
        "inboard-plug-b",
        "outboard-plug-b",
    ] {
        let d = a.dof.each.iter().find(|i| i.name == plug).unwrap();
        assert_eq!(d.freedoms, ["about z"], "{d:?}");
    }
    for m in ["pins-in-a", "pins-in-b"] {
        let m = a.mates.iter().find(|x| x.name == m).unwrap();
        assert_eq!(m.state, "consistent", "{m:?}");
    }
    let ama = a.dof.each.iter().find(|i| i.name == "ama-1").unwrap();
    assert!(ama.pending, "the board cannot close the loop: {ama:?}");

    // the planar count (Grübler): moving links, and joints of one freedom
    let mobility = |links: i64, joints: i64| 3 * links - 2 * joints;
    assert_eq!(
        mobility(3, 4),
        1,
        "two locked beams and the ama: a four-bar"
    );
    assert_eq!(mobility(4, 6), 0, "and one stay");
    assert_eq!(mobility(5, 8), -1, "and both: one redundant");

    // the swing, from where the platform stands: both beams turned by the
    // same small angle about their hull-side sockets, the ama carried without
    // turning; the beams keep their lengths, each stay would have to change
    let l = lets();
    let (ha, hb) = (
        [l["beam-a-x"], l["hull-socket-y"]],
        [l["beam-b-x"], l["hull-socket-y"]],
    );
    let span = l["ama-socket-sailing-y"] - l["hull-socket-y"];
    let turn = |p: [f64; 2], deg: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        [c * p[0] - s * p[1], s * p[0] + c * p[1]]
    };
    let out = l["lug-out"];
    let t1 = l["stay-1-turn"].to_radians();
    let (u1, u2) = ([t1.cos(), t1.sin()], [-t1.cos(), t1.sin()]);
    let length = |p: [f64; 2], q: [f64; 2], fall: f64| (q[0] - p[0]).hypot(q[1] - p[1]).hypot(fall);
    for deg in [0.0, 1.0, -1.0] {
        let swing = turn([0.0, span], deg);
        let (aa, ab) = (
            [ha[0] + swing[0], ha[1] + swing[1]],
            [hb[0] + swing[0], hb[1] + swing[1]],
        );
        near(length(ha, aa, 0.0), span, "beam a keeps its length");
        near(length(hb, ab, 0.0), span, "beam b keeps its length");
        let stay1 = length(
            [ha[0] + out * u1[0], ha[1] + out * u1[1]],
            [ab[0] - out * u1[0], ab[1] - out * u1[1]],
            200.0,
        );
        let stay2 = length(
            [hb[0] + out * u2[0], hb[1] + out * u2[1]],
            [aa[0] - out * u2[0], aa[1] - out * u2[1]],
            200.0,
        );
        if deg == 0.0 {
            near(stay1, 4855.3287, "stay 1 as drawn");
            near(stay2, 4855.3287, "stay 2 as drawn");
        } else {
            // a degree of swing (60 mm at the ama) stretches one stay and
            // slackens the other by about 40 mm
            assert!((stay1 - 4855.3287).abs() > 30.0, "{deg}: {stay1}");
            assert!((stay2 - 4855.3287).abs() > 30.0, "{deg}: {stay2}");
            assert!((stay1 - 4855.3287) * (stay2 - 4855.3287) < 0.0);
        }
    }
}

// ---- 3. Folded: overall width

/// The brief's limit (2): at most 2.55 m, stated in `proa-brief.cad` and
/// met, the board's verdict. The lee pod's lee side to the ama's outer
/// side, 2550: the ama is placed by the brief's 300 under the pod (Q16), so
/// the figure is the brief's arithmetic, read back from the build (and
/// nothing else stands outside the two).
#[test]
fn folded_overall_width_is_2550() {
    let limit = verdict(
        platform(),
        "limit proa.external-envelope.width :at-most 2550 mm :when folded",
        "folded",
    );
    assert_eq!(limit.verdict, Verdict::Met, "{limit:?}");
    near(limit.figure.unwrap(), 2550.0, "the board's figure");
    let v = state(platform(), "folded");
    let (lo, hi) = across(&v);
    let (lee, _) = bounds(&v, "lee-pod-1");
    let (_, ama) = bounds(&v, "ama-1");
    near(lo, lee[1], "the lee pod at the lee side");
    near(hi, ama[1], "the ama at the other");
    near(hi - lo, 2550.0, "overall width, folded");
}

// ---- 4. Folded: the ama's deck against the pads; its overlap under the pod

#[test]
fn folded_the_ama_deck_bears_on_both_pads_300_under_the_pod() {
    let v = state(platform(), "folded");
    let a = assembly(&v);
    let (ama_lo, ama_hi) = bounds(&v, "ama-1");
    for pad in ["pad-a", "pad-b"] {
        let (pad_lo, pad_hi) = bounds(&v, pad);
        near(
            pad_lo[2],
            ama_hi[2],
            "the pad's underside on the ama's deck",
        );
        // the pad stands over the ama's deck, inside its width
        assert!(pad_lo[1] >= ama_lo[1] && pad_hi[1] <= ama_hi[1], "{pad}");
        let i = a
            .interference
            .iter()
            .find(|i| (i.a == pad && i.b == "ama-1") || (i.a == "ama-1" && i.b == pad))
            .unwrap();
        assert!(i.touching && !i.interferes, "{i:?}");
        // the board cannot check it: the ama is tbd
        let m = a
            .mates
            .iter()
            .find(|m| m.name == format!("ama-on-{pad}"))
            .unwrap();
        assert_eq!(m.state, "pending", "{m:?}");
    }
    let (_, pod) = bounds(&v, "ama-pod-1");
    near(pod[1] - ama_lo[1], 300.0, "the ama's overlap under the pod");
    // the ama-side sockets stay outboard of the pod's edge (4.1)
    for seat in ["outboard-seat-a", "outboard-seat-b"] {
        let (lo, hi) = bounds(&v, seat);
        assert!((lo[1] + hi[1]) / 2.0 > pod[1], "{seat}");
    }
}

// ---- 5. Folded: the gap between the elbows

/// The brief (4.1): each half about 1.74 m, so the two fit in 3.7 m with
/// about 0.2 m to spare (3700 less twice 1740: 220). Measured between the
/// knuckles' tips, 25 past each hinge pin's line: 226, 6 more.
#[test]
fn folded_the_elbows_stand_226_apart() {
    let v = state(platform(), "folded");
    let joint = |beam: &str| {
        [
            format!("inboard-knuckle-{beam}"),
            format!("outboard-knuckle-{beam}"),
            format!("hinge-pin-{beam}"),
        ]
    };
    let a_tip = joint("a")
        .iter()
        .map(|n| bounds(&v, n).1[0])
        .fold(f64::NEG_INFINITY, f64::max);
    let b_tip = joint("b")
        .iter()
        .map(|n| bounds(&v, n).0[0])
        .fold(f64::INFINITY, f64::min);
    near(b_tip - a_tip, 226.0, "the elbows apart, folded");
    near(b_tip - a_tip - 220.0, 6.0, "against the brief's arithmetic");
    // each beam's halves lie along the hull, side by side 40 apart
    for beam in ["a", "b"] {
        let (ilo, ihi) = bounds(&v, &format!("inboard-half-{beam}"));
        let (olo, _) = bounds(&v, &format!("outboard-half-{beam}"));
        near(ihi[0] - ilo[0], 1740.0, "along the hull");
        near(olo[1] - ihi[1], 40.0, "beside each other");
    }
}

// ---- 6. Through the fold: nothing clashes

/// The fold, as this file's arithmetic says it (the board cannot close the
/// loop through the tbd halves, so it cannot move the linkage): each
/// hull-side half turned `beta` about its socket toward the other beam, the
/// joint open twice that, the ama-side half turned `beta` back about its own
/// socket; with the hinge pin offset beside the beam the two halves are
/// equal links about it, and the ama comes straight in. The folding state's
/// `let`s, by name, at `beta`.
fn station(beta: f64) -> Vec<(String, f64)> {
    let l = lets();
    let rot = |deg: f64, p: [f64; 2]| {
        let (s, c) = deg.to_radians().sin_cos();
        [c * p[0] - s * p[1], s * p[0] + c * p[1]]
    };
    let add = |a: [f64; 2], b: [f64; 2]| [a[0] + b[0], a[1] + b[1]];
    let sub = |a: [f64; 2], b: [f64; 2]| [a[0] - b[0], a[1] - b[1]];
    // the joint's frame: the hull-side socket's axis 1712 from the pin line
    let reach = -l["hull-half-x"] + l["beam-end-x"];
    let pin = [0.0, l["hinge-pin-y"]];
    let side = l["beam-side-y"];
    let hull_corner = [l["hull-half-x"], side];
    let ama_corner = [l["ama-half-x"], side];
    let norm = |a: f64| {
        let a = (a + 180.0).rem_euclid(360.0) - 180.0;
        if a == -180.0 { 180.0 } else { a }
    };
    let mut out = Vec::new();
    let mut socket_y = Vec::new();
    for (beam, x, sign) in [("a", l["beam-a-x"], 1.0), ("b", l["beam-b-x"], -1.0)] {
        let hull = [x, l["hull-socket-y"]];
        let phi = sign * (90.0 - beta);
        let gamma = sign * 2.0 * beta;
        // beam a's hull side is the joint's -x, beam b's its +x
        let t = add(hull, rot(phi, [sign * reach, 0.0]));
        let (inb, outb) = if sign > 0.0 {
            (hull_corner, ama_corner)
        } else {
            (ama_corner, hull_corner)
        };
        let ok = add(t, rot(phi, sub(pin, rot(gamma, pin))));
        let ih = add(t, rot(phi, inb));
        let oh = add(t, rot(phi, add(pin, rot(gamma, sub(outb, pin)))));
        let socket = add(
            t,
            rot(phi, add(pin, rot(gamma, [sign * reach, -l["hinge-pin-y"]]))),
        );
        near(socket[0], x, "the ama comes straight in");
        socket_y.push(socket[1]);
        for (name, v) in [
            (format!("inboard-knuckle-{beam}-folding-x"), t[0]),
            (format!("inboard-knuckle-{beam}-folding-y"), t[1]),
            (format!("inboard-knuckle-{beam}-folding-turn"), norm(phi)),
            (format!("outboard-knuckle-{beam}-folding-x"), ok[0]),
            (format!("outboard-knuckle-{beam}-folding-y"), ok[1]),
            (
                format!("outboard-knuckle-{beam}-folding-turn"),
                norm(phi + gamma),
            ),
            (format!("inboard-half-{beam}-folding-x"), ih[0]),
            (format!("inboard-half-{beam}-folding-y"), ih[1]),
            (format!("outboard-half-{beam}-folding-x"), oh[0]),
            (format!("outboard-half-{beam}-folding-y"), oh[1]),
        ] {
            out.push((name, v));
        }
    }
    near(socket_y[0], socket_y[1], "both ama-side sockets abreast");
    let y = socket_y[0];
    let lug = l["lug-in"] * (-l["lug-2-ama-turn"]).to_radians().sin();
    out.push(("ama-socket-folding-y".to_owned(), y));
    out.push((
        "ama-folding-y".to_owned(),
        y - l["ama-socket-off"] - l["ama-width"] / 2.0,
    ));
    out.push(("outboard-lug-folding-y".to_owned(), y - lug));
    out
}

/// The folding state as written is the fold's middle station: its `let`s are
/// the arithmetic's at 45 degrees; at the ends the arithmetic gives the
/// sailing and folded states' sockets.
#[test]
fn folding_as_written_is_the_middle_station() {
    let l = lets();
    for (name, v) in station(45.0) {
        assert!(
            (l[&name] - v).abs() < 1e-9,
            "{name}: {} against {v}",
            l[&name]
        );
    }
    let at = |beta: f64| {
        station(beta)
            .into_iter()
            .find(|(n, _)| n == "ama-socket-folding-y")
            .unwrap()
            .1
    };
    near(at(0.0), l["ama-socket-sailing-y"], "unfolded");
    near(at(90.0), l["ama-socket-folded-y"], "folded");
    // the elbow passes over centre: the hinge pin stands beside the beam's
    // line, so straight the two halves (each 1712 along and 100 across to
    // the pin) are not quite in line, and the ama first goes out, at most by
    // the two in line less the span, 5.836, about 3.3 degrees in, before it
    // comes in
    let reach = -l["hull-half-x"] + l["beam-end-x"];
    let span = l["ama-socket-sailing-y"] - l["hull-socket-y"];
    let in_line = 2.0 * reach.hypot(l["hinge-pin-y"]) - span;
    near(in_line, 5.8361, "the two links in line, less the span");
    let (out, at_deg) = (0..=60)
        .map(|k| {
            (
                at(f64::from(k) * 0.1) - l["ama-socket-sailing-y"],
                f64::from(k) * 0.1,
            )
        })
        .fold(
            (f64::NEG_INFINITY, 0.0),
            |m, x| if x.0 > m.0 { x } else { m },
        );
    assert!(
        out <= in_line && out > in_line - 0.01,
        "{out} against {in_line}"
    );
    assert!((3.0..=3.6).contains(&at_deg), "{at_deg}");
}

/// The folding state at a station: the copied corpus, laid out as the
/// project lays it out (`examples/proa/`, the brief beside the platform,
/// cad-core-061), with the folding `let`s at `beta` and the other two
/// states' blocks taken out.
fn build_station(beta: f64) -> Outcome {
    let top = PathBuf::from(format!("target/proa-platform/station-{beta}"));
    let _ = std::fs::remove_dir_all(&top);
    let d = top.join("examples/proa");
    std::fs::create_dir_all(&d).unwrap();
    for e in std::fs::read_dir(examples().join("proa")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad") {
            std::fs::copy(&p, d.join(p.file_name().unwrap())).unwrap();
        }
    }
    let sizes = std::fs::read_to_string(d.join("platform-sizes.cad")).unwrap();
    let values = station(beta);
    let stepped: Vec<String> = sizes
        .lines()
        .map(|line| {
            let w: Vec<&str> = line.split_whitespace().collect();
            match values
                .iter()
                .find(|(n, _)| w.len() > 3 && w[0] == "let" && w[1] == n)
            {
                Some((n, v)) => format!("let {n} {v:.10} {}", w[3]),
                None => line.to_owned(),
            }
        })
        .collect();
    std::fs::write(d.join("platform-sizes.cad"), stepped.join("\n")).unwrap();
    let source = std::fs::read_to_string(d.join("platform.cad")).unwrap();
    let mut kept = Vec::new();
    let mut skipping = false;
    for line in source.lines() {
        if line.starts_with("variant :as sailing") || line.starts_with("variant :as folded") {
            skipping = true;
        }
        if line.trim().is_empty() {
            skipping = false;
        }
        if !skipping {
            kept.push(line);
        }
    }
    std::fs::write(d.join("platform.cad"), kept.join("\n")).unwrap();
    build_file(&d.join("platform.cad"), &top.join("out"))
}

/// Nothing clashes at the fold's middle station (the state as written) or at
/// 15, 30, 60 and 75 degrees, each the same source with the folding `let`s
/// stepped; at each the ama is where the arithmetic puts it, straight in.
#[test]
fn folding_nothing_clashes_at_15_30_45_60_75_degrees() {
    let v = state(platform(), "folding");
    let (lo, _) = bounds(&v, "ama-1");
    near(
        lo[1],
        lets()["ama-folding-y"],
        "the ama at the middle station",
    );
    for beta in [15.0, 30.0, 60.0, 75.0] {
        let o = build_station(beta);
        let names: Vec<&str> = o.variants().iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["folding"], "{beta}");
        let (_, s) = &o.variants()[0];
        standing(s, &format!("folding at {beta} deg"));
        let y = station(beta)
            .into_iter()
            .find(|(n, _)| n == "ama-folding-y")
            .unwrap()
            .1;
        let (lo, _) = bounds(s, "ama-1");
        near(lo[1], y, "the ama where the arithmetic puts it");
        near(lo[0], lets()["ama-corner-x"], "straight in");
    }
}

// ---- the brief's tree on the drawing (cad-core-058)

/// The platform's text as one state builds it: the design's own lines and
/// that state's blocks (`variant :as <state>` to the next blank line), the
/// others blanked, as the engine splits it.
fn state_text(source: &str, state: &str) -> String {
    let mut out = String::new();
    let mut open: Option<&str> = None;
    for l in source.lines() {
        let mut w = l.split_whitespace();
        if let (Some("variant"), Some(":as"), Some(name)) = (w.next(), w.next(), w.next()) {
            open = Some(name);
        } else if l.trim().is_empty() {
            open = None;
        }
        if open.is_none_or(|o| o == state) {
            out.push_str(l);
        }
        out.push('\n');
    }
    out
}

/// The platform brings in its brief, the 8 m brief kept beside it as the
/// engine's proof (`brief "proa-brief.cad"`, resting on v0.19 of the proa's
/// V&S; cad-core-061: no test reads the owner's live briefs), and each state
/// checks clean, with no kernel: every one of its instances realises a path
/// of the brief (40 sailing; the stays and the lock pins are sailing's
/// own), each connection's feet landing on what realises its ends.
#[test]
fn each_state_checks_with_every_instance_realising_a_path_of_the_brief() {
    use cad_board::api::core::Ops;
    use cad_engine::api::build::check_design;
    use cad_vocab::api::lexicon::Lexicon;
    let source = std::fs::read_to_string(examples().join("proa/platform.cad")).unwrap();
    assert!(
        source
            .lines()
            .any(|l| l.starts_with("brief \"proa-brief.cad\"")),
        "the platform brings in the brief beside it"
    );
    let brief = std::fs::read_to_string(examples().join("proa/proa-brief.cad")).unwrap();
    assert!(
        brief.contains(":vision-and-scope \"../../docs/eop/EOP-VS-PROA-001_v0.19.md\""),
        "the proof's brief rests on v0.19"
    );
    for (state, drawn) in STATES.into_iter().zip([40, 36, 36]) {
        let r = check_design(
            &state_text(&source, state),
            &Lexicon::base().unwrap(),
            &examples().join("proa"),
        );
        let errors: Vec<String> = r
            .problems()
            .iter()
            .filter(|p| p.is_error())
            .map(|p| {
                format!(
                    "{} {} (line {})",
                    p.kind.code(),
                    p.kind.message(),
                    p.loc.line
                )
            })
            .collect();
        assert!(errors.is_empty(), "{state}: {errors:#?}");
        let concept = r.concept().expect("the brief's tree");
        assert_eq!(concept.nodes()[0], ("proa", "product"));
        let realising: Vec<&str> = r
            .realisations()
            .iter()
            .flat_map(|x| x.instances().iter().map(|(i, _)| i.as_str()))
            .collect();
        assert_eq!(realising.len(), drawn, "{state}: {realising:?}");
        let instances = r
            .board()
            .iter::<cad_board::api::assembly::InstanceId>()
            .len();
        assert_eq!(instances, drawn, "{state}: every instance realises a path");
        // the measure the brief names by its own parts, through what realises them
        let span = r
            .brief()
            .iter()
            .find(|s| s.text() == "define proa.sailing-span :from main-hull.front :to ama.back")
            .unwrap();
        assert_eq!(
            span.reading(),
            Err("read between two instances' faces, not along the whole"),
            "{state}"
        );
    }
}

/// The verdict of a realised instance in a state, as the build gives it.
fn realised<'a>(o: &'a Outcome, statement: &str, state: &str) -> &'a VerdictFacts {
    o.brief()
        .iter()
        .find(|v| v.statement == statement && v.state.as_deref() == Some(state))
        .unwrap_or_else(|| panic!("{statement} @ {state}: {:?}", o.brief()))
}

/// The drawing held against its brief (cad-core-058; ruling 1 on
/// cad-core-057, it lands breached): in each state each realised instance
/// is held inside its box at its place, in the brief's frame taken from the
/// hull body, which realises the brief's first box (brief = drawn + (4000,
/// 450, 500): the brief's stern, lee side and hull bottom against the
/// drawing's mid-hull, centre line and water). Sailing, every part but the
/// hull body is outside its box, each named with how far and where: the
/// figures cad-core-057 measured by hand. The design is breached, not
/// failed; nothing answers to no path; the one-piece beam, the rig and the
/// boards are not drawn, and that is no fault.
#[test]
fn the_platform_is_breached_by_each_part_outside_its_box() {
    let o = platform();
    assert_eq!(o.status(), Status::Breached, "{:?}", o.failures());
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let states: Vec<&str> = o
        .realised()
        .iter()
        .map(|r| r.state.as_deref().unwrap())
        .collect();
    assert_eq!(states, STATES);
    for r in o.realised() {
        assert_eq!(r.frame, Some([4000.0, 450.0, 500.0]), "{r:?}");
        assert_eq!(r.from, "from `hull-1`, realising `proa.hulls.main-hull`");
        assert_eq!(
            r.draws,
            ["proa.beams.main-beam.twin-jointed (preferred); one-piece not drawn"]
        );
        assert_eq!(
            r.not_drawn,
            [
                "proa.beams.main-beam.one-piece",
                "proa.beams.main-beam.one-piece.beam",
                "proa.rig",
                "proa.boards"
            ]
        );
        assert!(r.unanswered.is_empty(), "{r:?}");
    }
    let hull = realised(o, "realise proa.hulls.main-hull :by hull-1", "sailing");
    assert_eq!(hull.verdict, Verdict::Met, "{hull:?}");
    // sailing: how far each part stands outside its box, and where
    for (statement, by, why) in [
        (
            "realise proa.hulls.main-hull.lee-pod :by lee-pod-1",
            1050.0,
            "outside its box by 1050 mm along x and 200 mm up z (drawn x 1750..6250 z 1100..1700; box x 2800..5200 z 900..1500)",
        ),
        (
            "realise proa.hulls.main-hull.seat-pod :by ama-pod-1",
            250.0,
            "outside its box by 250 mm along x and 200 mm across y (drawn x 1750..6250 y 900..1500; box x 2000..6000 y 1100..1500)",
        ),
        (
            "realise proa.hulls.ama :by ama-1",
            64.0,
            "outside its box by 64 mm across y (drawn y 4424..4974; box y 4360..4910)",
        ),
        (
            "realise proa.beams.main-beam.twin-jointed.inner-half[1] :by inboard-half-a",
            175.0,
            "outside its box by 30 mm across y and 175 mm up z (drawn y 1310..3050 z 1285..1485; box y 1340..3080 z 1150..1310); it stands on `proa.hull-side-sockets`'s fittings, whose height the brief does not carry yet (a connection's envelope follows)",
        ),
        (
            "realise proa.beams.main-beam.twin-jointed.inner-half[2] :by inboard-half-b",
            175.0,
            "outside its box by 30 mm across y and 175 mm up z (drawn y 1310..3050 z 1285..1485; box y 1340..3080 z 1150..1310); it stands on `proa.hull-side-sockets`'s fittings, whose height the brief does not carry yet (a connection's envelope follows)",
        ),
        (
            "realise proa.beams.main-beam.twin-jointed.outer-half[1] :by outboard-half-a",
            175.0,
            "outside its box by 74 mm across y and 175 mm up z (drawn y 3154..4894 z 1085..1485; box y 3080..4820 z 1150..1310); it stands on `proa.ama-side-sockets`'s fittings, whose height the brief does not carry yet (a connection's envelope follows)",
        ),
        (
            "realise proa.beams.main-beam.twin-jointed.outer-half[2] :by outboard-half-b",
            175.0,
            "outside its box by 74 mm across y and 175 mm up z (drawn y 3154..4894 z 1085..1485; box y 3080..4820 z 1150..1310); it stands on `proa.ama-side-sockets`'s fittings, whose height the brief does not carry yet (a connection's envelope follows)",
        ),
    ] {
        let v = realised(o, statement, "sailing");
        assert_eq!(v.verdict, Verdict::NotMet, "{v:?}");
        near(v.by.unwrap(), by, statement);
        assert_eq!(v.reason.as_deref(), Some(why), "{statement}");
    }
    // folded, the ama is inside its box under the pod; the second beam is
    // folded the other way from the brief's (the brief folds both beams the
    // same way, plain copies)
    let ama = realised(o, "realise proa.hulls.ama :by ama-1", "folded");
    assert_eq!(ama.verdict, Verdict::Met, "{ama:?}");
    let b = realised(
        o,
        "realise proa.beams.main-beam.twin-jointed.inner-half[2] :by inboard-half-b",
        "folded",
    );
    near(b.by.unwrap(), 1580.0, "beam b folded the other way");
    // folding, the sockets and the fold joints allow a turn: the halves and
    // the ama carried across them are free to move, and their boxes cannot
    // say where they stand (ruling 1 on cad-core-058); the hull and its pods
    // are judged as in the other states
    // each named by the moving connection nearest it
    for (statement, across) in [
        (
            "realise proa.beams.main-beam.twin-jointed.inner-half[1] :by inboard-half-a",
            "hull-side-sockets",
        ),
        (
            "realise proa.beams.main-beam.twin-jointed.inner-half[2] :by inboard-half-b",
            "hull-side-sockets",
        ),
        (
            "realise proa.beams.main-beam.twin-jointed.outer-half[1] :by outboard-half-a",
            "fold-joints",
        ),
        (
            "realise proa.beams.main-beam.twin-jointed.outer-half[2] :by outboard-half-b",
            "fold-joints",
        ),
        ("realise proa.hulls.ama :by ama-1", "ama-side-sockets"),
    ] {
        let v = realised(o, statement, "folding");
        assert_eq!(v.verdict, Verdict::NotYetTestable, "{v:?}");
        assert_eq!(
            v.reason,
            Some(format!(
                "free to move in this state: across `proa.{across}`, which allows turn about z"
            )),
            "{statement}"
        );
    }
    let hull = realised(o, "realise proa.hulls.main-hull :by hull-1", "folding");
    assert_eq!(hull.verdict, Verdict::Met, "{hull:?}");
    let pod = realised(
        o,
        "realise proa.hulls.main-hull.lee-pod :by lee-pod-1",
        "folding",
    );
    assert_eq!(pod.verdict, Verdict::NotMet, "{pod:?}");
}

/// What rests on 4.2, asked of the platform (cad-core-058; ruling 6 on
/// cad-core-057), with no kernel: the brief's list, then each realise line
/// whose path rests on a line resting on 4.2, its own or one above it (the
/// halves under twin-jointed and the beams' module, the sockets, fold
/// joints, clamp and stays by the lines that make them), the part files
/// those instances are made from, and the designs to rebuild.
#[test]
fn what_rests_on_4_2_is_drawn_in_the_platform_and_named_to_rebuild() {
    use cad_engine::api::build::brief_list;
    use cad_vocab::api::brief::print::Asking;
    let list = brief_list(
        &examples().join("proa/platform.cad"),
        &Asking::RestsOn("4.2".to_owned()),
    )
    .unwrap();
    let drawn = &list[list.find("drawn under it").unwrap()..];
    assert_eq!(
        drawn,
        "drawn under it, in platform.cad
  line 276  realise proa.fold-joints :copy 1 :by lock-pin-a (sailing only)
  line 277  realise proa.fold-joints :copy 2 :by lock-pin-b (sailing only)
  line 278  realise proa.diagonal-stays :by stay-1 stay-2 (sailing only)
  line 330  realise proa.beams.main-beam.twin-jointed.inner-half :by inboard-half-a inboard-half-b
  line 331  realise proa.beams.main-beam.twin-jointed.outer-half :by outboard-half-a outboard-half-b
  line 334  realise proa.hull-side-sockets :copy 1 :by inboard-seat-a inboard-liner-a inboard-plug-a inboard-bolt-a
  line 335  realise proa.hull-side-sockets :copy 2 :by inboard-seat-b inboard-liner-b inboard-plug-b inboard-bolt-b
  line 336  realise proa.ama-side-sockets :copy 1 :by outboard-seat-a outboard-liner-a outboard-plug-a outboard-bolt-a
  line 337  realise proa.ama-side-sockets :copy 2 :by outboard-seat-b outboard-liner-b outboard-plug-b outboard-bolt-b
  line 338  realise proa.fold-joints :copy 1 :by inboard-knuckle-a outboard-knuckle-a hinge-pin-a
  line 339  realise proa.fold-joints :copy 2 :by inboard-knuckle-b outboard-knuckle-b hinge-pin-b
  line 340  realise proa.ama-clamp :by pad-a pad-b
  line 341  realise proa.diagonal-stays :by inboard-lug-a inboard-lug-b outboard-lug-a outboard-lug-b
part files
  draw-bolt.cad
  hinge-pin.cad
  knuckle-ama.cad
  knuckle-hull.cad
  liner.cad
  lock-pin.cad
  plug.cad
  saddle-pad.cad
  seat.cad
  stay-lug.cad
  stay.cad
designs to rebuild
  platform.cad
  fold-joint.cad
  socket.cad
"
    );
    // the brief's own list first, as the command gives it of the brief
    assert!(list.starts_with("resting on 4.2\n  line 18  define proa.sailing :kind state\n"));
    // a section nothing drawn rests on: the brief's list, nothing drawn
    let list = brief_list(
        &examples().join("proa/platform.cad"),
        &Asking::RestsOn("5".to_owned()),
    )
    .unwrap();
    assert!(
        list.ends_with("drawn under it, in platform.cad\n  none\npart files\n  none\ndesigns to rebuild\n  none\n"),
        "{list}"
    );
}
