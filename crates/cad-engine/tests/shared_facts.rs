//! The two kernels' facts files, side by side (T5.5): `conformance/1.1.4*.facts`
//! (FreeCAD, OCCT) and `conformance/fusion-2706.1.17.facts` (Fusion, Parasolid),
//! one design a row. What the two kernels are asked to agree on is equal between
//! the files: the status, the body's solids, validity and volume (to a tolerance),
//! the counts of every step under the profile each kernel reports, the interfaces
//! resolved, the liveness ledger, the instances and the interference. What is each
//! kernel's own is not compared and is checked to be its own: the documents' and
//! exports' digests, the face names, the kernel-call budget, the drawn dimensions
//! (Fusion has no drawing office) and the `seconds` Fusion records. No Fusion is
//! started: these are the files as recorded.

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

use cad_engine::api::conformance::read_facts;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

type Facts = BTreeMap<(String, String), String>;

/// How near two lengths, volumes or coordinates of the two kernels are to one
/// another, in mm, mm³ or a fraction: the larger of an absolute and a relative bound.
const ABS: f64 = 1e-3;
const REL: f64 = 1e-5;
/// The volume two placed shapes have in common is a boolean each kernel makes: it
/// agrees to this fraction (measured: the worst pair, 7.6e-5).
const COMMON_REL: f64 = 1e-4;

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn load(file: &str, prefix: &str) -> Facts {
    let text = std::fs::read_to_string(root().join("conformance").join(file)).unwrap();
    read_facts(&text)
        .into_iter()
        .map(|((e, k), v)| ((format!("{prefix}{e}"), k), v))
        .collect()
}

/// OCCT's two files as one, the toolroom's designs named by their directory as the
/// Fusion record names them.
fn occt() -> Facts {
    let mut f = load("1.1.4.facts", "");
    f.extend(load("1.1.4.toolroom.facts", "toolroom-lathe/"));
    f
}

fn fusion() -> Facts {
    load("fusion-2706.1.17.facts", "")
}

fn designs(f: &Facts) -> BTreeSet<&str> {
    f.keys().map(|(e, _)| e.as_str()).collect()
}

/// A key without the variant it is under: a variant's facts are held to what the
/// design's own are.
fn bare(key: &str) -> &str {
    let mut k = key;
    while let Some(rest) = k.strip_prefix("variant.") {
        k = rest.split_once('.').map_or("", |(_, r)| r);
    }
    k
}

fn family(key: &str) -> &str {
    bare(key).split('.').next().unwrap_or("")
}

/// The numbers in a fact, and the rest of it with them taken out.
fn split_numbers(v: &str) -> (String, Vec<f64>) {
    let (mut text, mut nums, mut cur) = (String::new(), Vec::new(), String::new());
    let flush = |cur: &mut String, text: &mut String, nums: &mut Vec<f64>| {
        if cur.is_empty() {
            return;
        }
        match cur.parse::<f64>() {
            Ok(n) if cur.contains('.') => {
                nums.push(n);
                text.push('#');
            }
            _ => text.push_str(cur),
        }
        cur.clear();
    };
    for c in v.chars() {
        if c.is_ascii_digit() || c == '.' || (c == '-' && cur.is_empty()) {
            cur.push(c);
        } else {
            flush(&mut cur, &mut text, &mut nums);
            text.push(c);
        }
    }
    flush(&mut cur, &mut text, &mut nums);
    (text, nums)
}

/// Two facts alike but for their decimals, which are within the tolerance (a
/// signed zero is a zero).
fn alike(a: &str, b: &str) -> bool {
    alike_within(a, b, REL)
}

fn alike_within(a: &str, b: &str, rel: f64) -> bool {
    let ((ta, na), (tb, nb)) = (split_numbers(a), split_numbers(b));
    ta == tb
        && na.len() == nb.len()
        && na
            .iter()
            .zip(&nb)
            .all(|(x, y)| (x - y).abs() <= ABS.max(rel * x.abs().max(y.abs())))
}

/// `(V,E,F,L,S,G) solids n` from `predicted (…) solids n`.
fn counts(v: &str) -> Option<([i64; 6], i64, String)> {
    let (source, rest) = v.split_once(" (")?;
    let (nums, solids) = rest.split_once(") solids ")?;
    let n: Vec<i64> = nums
        .split(',')
        .map(|x| x.trim().parse().ok())
        .collect::<Option<_>>()?;
    Some((
        [
            *n.first()?,
            *n.get(1)?,
            *n.get(2)?,
            *n.get(3)?,
            *n.get(4)?,
            *n.get(5)?,
        ],
        solids.parse().ok()?,
        source.to_owned(),
    ))
}

/// The predicted steps at which Parasolid's profile also drops vertices, not only a
/// seam's edge and loop: a pocket across a turned wall, the cut's ends on the cylinder
/// being arcs of its own and not the wall's seam's (`substrate/fusion-2706.1.17.profile`,
/// the keyed, bolted and slotted rows). Exactly these; one more, or one fewer, is read.
const VERTEX_TERMS: [(&str, &str); 5] = [
    ("drive-pulley", "feature.keyed"),
    ("motor-pulley", "feature.keyed"),
    ("spindle", "feature.bolted"),
    ("spindle", "feature.keyed"),
    ("spindle", "feature.slotted"),
];

/// The pairs at which the two kernels' nested distances differ, and are said to
/// (found by this test's first run, the receipt's finding): the toolroom lathe's
/// quick-change box, whose parts' minimum distance Fusion reads from copies in the
/// assembly's space.
const DISTANCES_THAT_DIFFER: [&str; 2] = [
    "interference.qsm-1's back-stage-wheel.qsm-1's coarse-selector.distance",
    "interference.qsm-1's housing-1.qsm-1's coarse-selector.distance",
];

#[test]
fn both_files_hold_the_same_designs() {
    let (o, f) = (occt(), fusion());
    assert_eq!(designs(&o), designs(&f));
    assert_eq!(designs(&f).len(), 102);
}

#[test]
fn status_liveness_and_body_are_equal() {
    let (o, f) = (occt(), fusion());
    let mut off = Vec::new();
    for ((e, k), v) in &f {
        let fam = family(k);
        let shared = matches!(
            bare(k),
            "status" | "liveness" | "body.solids" | "body.valid" | "needs-rehearsal"
        ) || fam == "needs-rehearsal";
        if shared && o.get(&(e.clone(), k.clone())) != Some(v) {
            off.push(format!(
                "{e} {k}: OCCT {:?}, Fusion {v:?}",
                o.get(&(e.clone(), k.clone()))
            ));
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

#[test]
fn volumes_and_boxes_are_equal_to_the_tolerance() {
    let (o, f) = (occt(), fusion());
    let mut off = Vec::new();
    let mut checked = 0;
    for ((e, k), v) in &f {
        let b = bare(k);
        if matches!(b, "body.volume" | "body.bbox" | "body.mass")
            || b.starts_with("instance.")
            || b == "assembly"
            || b.starts_with("frame.")
        {
            checked += 1;
            match o.get(&(e.clone(), k.clone())) {
                Some(w) if alike(w, v) => {}
                w => off.push(format!("{e} {k}: OCCT {w:?}, Fusion {v:?}")),
            }
        }
    }
    assert!(checked > 600, "{checked}");
    assert!(off.is_empty(), "{off:#?}");
}

/// Euler–Poincaré on the counts `(V,E,F,L,S,G)`: V − E + 2F − L = 2(S − G).
fn balanced(c: [i64; 6]) -> bool {
    c[0] - c[1] + 2 * c[2] - c[3] == 2 * (c[4] - c[5])
}

#[test]
fn counts_differ_only_by_the_profiles_seam_term() {
    let (o, f) = (occt(), fusion());
    let (mut predicted, mut settled, mut seamed, mut off) = (0, 0, 0, Vec::new());
    let mut vertex_terms = 0;
    for ((e, k), v) in &f {
        if !k.starts_with("feature.") || k.starts_with("variant.") {
            continue;
        }
        let Some(w) = o.get(&(e.clone(), k.clone())) else {
            off.push(format!("{e} {k}: OCCT has none"));
            continue;
        };
        let (Some((fc, fs, fsrc)), Some((oc, os, osrc))) = (counts(v), counts(w)) else {
            // a step one kernel did not count
            if v != w {
                off.push(format!("{e} {k}: OCCT {w:?}, Fusion {v:?}"));
            }
            continue;
        };
        let k_seams = oc[1] - fc[1];
        // the faces, shells, genus and solids are one body's whatever the kernel; each
        // kernel's counts balance on their own
        let mut same = fs == os && fc[2] == oc[2] && fc[4] == oc[4] && fc[5] == oc[5];
        same &= balanced(fc) && balanced(oc);
        if fsrc == "predicted" && osrc == "predicted" {
            predicted += 1;
            // a prediction on each profile: a periodic wall's seam is an edge and a loop
            // OCCT has and Parasolid has not, nothing else
            if VERTEX_TERMS.contains(&(e.as_str(), k.as_str())) {
                // two vertices fewer, balanced by the Euler check above
                vertex_terms += 1;
                same &= fc[0] == oc[0] - 2 && k_seams > 0;
            } else {
                same &= fc[0] == oc[0] && k_seams >= 0 && fc[3] - oc[3] == k_seams;
            }
            if k_seams > 0 {
                seamed += 1;
            }
        } else {
            // settled by the kernel (a pocket across a turned wall, a slot, a key): the
            // kernel's own count, its vertices and edges its own (the profile rows,
            // substrate/fusion-2706.1.17.profile)
            settled += 1;
        }
        if !same {
            off.push(format!("{e} {k}: OCCT {w:?}, Fusion {v:?}"));
        }
    }
    assert!(
        predicted > 150 && settled > 50 && seamed > 100,
        "{predicted} predicted, {settled} settled, {seamed} with a seam"
    );
    assert_eq!(vertex_terms, VERTEX_TERMS.len());
    assert!(off.is_empty(), "{off:#?}");
}

#[test]
fn interfaces_resolve_alike_though_each_kernel_names_its_faces() {
    let (o, f) = (occt(), fusion());
    let name = |v: &str| {
        // `resolved to Face11 Face7`: the state and how many elements, not which names
        v.split_whitespace()
            .map(|w| {
                let w = w.trim_end_matches(',');
                if let Some(kind) = ["Face", "Edge", "Vertex"].into_iter().find(|k| {
                    w.strip_prefix(k)
                        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
                }) {
                    kind
                } else {
                    w
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (mut checked, mut off) = (0, Vec::new());
    for ((e, k), v) in &f {
        if family(k) != "interface" {
            continue;
        }
        checked += 1;
        match o.get(&(e.clone(), k.clone())) {
            Some(w) if name(w) == name(v) => {}
            w => off.push(format!("{e} {k}: OCCT {w:?}, Fusion {v:?}")),
        }
    }
    assert!(checked > 400, "{checked}");
    assert!(off.is_empty(), "{off:#?}");
}

#[test]
fn interference_is_equal_but_for_the_nested_distances_named() {
    let (o, f) = (occt(), fusion());
    let (mut checked, mut off, mut differ) = (0, Vec::new(), BTreeSet::new());
    for ((e, k), v) in &f {
        if family(k) != "interference" {
            continue;
        }
        checked += 1;
        match o.get(&(e.clone(), k.clone())) {
            Some(w) if alike_within(w, v, COMMON_REL) => {}
            Some(_) if DISTANCES_THAT_DIFFER.contains(&bare(k)) => {
                differ.insert(bare(k).to_owned());
            }
            w => off.push(format!("{e} {k}: OCCT {w:?}, Fusion {v:?}")),
        }
    }
    assert!(checked > 900, "{checked}");
    assert!(off.is_empty(), "{off:#?}");
    // the exceptions are exactly the two named: one fixed or one more is a change to read
    assert_eq!(differ.len(), DISTANCES_THAT_DIFFER.len(), "{differ:?}");
}

#[test]
fn a_dimension_is_drawn_by_one_kernel_and_read_by_none_of_the_other() {
    let (o, f) = (occt(), fusion());
    let mut off = Vec::new();
    let mut undrawn = 0;
    for ((e, k), v) in &f {
        if family(k) != "dimension" {
            continue;
        }
        let w = o.get(&(e.clone(), k.clone())).unwrap();
        if v == "None drawn None" {
            undrawn += 1;
        } else if !alike(w, v) {
            off.push(format!("{e} {k}: OCCT {w:?}, Fusion {v:?}"));
        }
    }
    assert!(undrawn > 30, "{undrawn}");
    assert!(off.is_empty(), "{off:#?}");
}

#[test]
fn digests_and_seconds_are_each_kernels_own() {
    let (o, f) = (occt(), fusion());
    // the documents and exports FreeCAD wrote are its own; Fusion records none of them
    assert!(
        f.keys()
            .all(|(_, k)| !k.starts_with("fcstd.") && !k.starts_with("export."))
    );
    assert!(o.keys().any(|(_, k)| k.starts_with("fcstd.")));
    // `seconds` is Fusion's, one a design, a number; OCCT records none, and nothing compares it
    assert!(o.keys().all(|(_, k)| k != "seconds"));
    let mut n = 0;
    for ((_, k), v) in &f {
        if k == "seconds" {
            n += 1;
            assert!(v.parse::<f64>().is_ok(), "{v}");
        }
    }
    assert_eq!(n, 102);
}
