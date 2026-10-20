//! The T2.4a smoke test, `examples/cube-drawing.cad`: a 50 mm cube on one A4
//! sheet, a third-angle projection group from the front, top and right at 1:1
//! (re-expressed with `views` in T2.4, ruling 1 on cad-ref-005), the width
//! dimensioned across the front view and the height up the right view, the
//! sheet written out as DXF.
//! It checks clean, builds Built with both dimensions read back from the
//! kernel as 50, exports DXF headless, and regenerates byte-stable: built
//! twice from the same source, the .FCStd's entries and the DXF are equal once
//! what FreeCAD makes up afresh each run is taken out (see `normalise`).

use cad_engine::api::{Executor, Outcome, Source, Status, build};
use cad_vocab::api::{Lexicon, check};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const SOURCE: &str = include_str!("../../../examples/cube-drawing.cad");

fn dir(name: &str) -> PathBuf {
    Path::new("target/engine-out").join(name)
}

/// A dimension as the smoke test reads it: name, view, kind, the board's
/// number and the kernel's.
type Dimensioned<'a> = (&'a str, &'a str, &'a str, Option<f64>, Option<f64>);

fn built(name: &str) -> (Outcome, PathBuf) {
    let out = dir(name);
    let _ = std::fs::remove_dir_all(&out);
    let o = build(SOURCE, &out);
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    (o, out)
}

/// The entries of a .FCStd (a zip), by name, read with the system's `unzip`.
fn entries(fcstd: &Path) -> BTreeMap<String, Vec<u8>> {
    let list = Command::new("unzip")
        .arg("-Z1")
        .arg(fcstd)
        .output()
        .expect("unzip lists the document");
    String::from_utf8_lossy(&list.stdout)
        .lines()
        .map(|name| {
            let body = Command::new("unzip")
                .arg("-p")
                .arg(fcstd)
                .arg(name)
                .output()
                .expect("unzip reads an entry");
            (name.to_owned(), body.stdout)
        })
        .collect()
}

/// The ids of the document's objects, in the order the document lists them.
fn object_ids(document: &str) -> Vec<u64> {
    document
        .lines()
        .filter(|l| l.trim_start().starts_with("<Object type="))
        .filter_map(|l| {
            let at = l.find(" id=\"")? + 5;
            l[at..].split('"').next()?.parse().ok()
        })
        .collect()
}

/// Replace what FreeCAD makes up afresh on every run, and nothing else:
///
/// * the timestamps, `CreationDate` and `LastModifiedDate`;
/// * the document's `Uid`, a random UUID;
/// * the object ids: a process starts its counter at a random number (probed:
///   three runs of one script gave 702, 3069 and 80), and the ids reach the
///   element map's tags (`:H<hex id>`, `:H-<hex id>`), its numbered lines
///   (the fourth field) and the `id="…"` of each object. Each becomes its
///   object's place in the document, so a changed reference still shows.
fn normalise(name: &str, bytes: &[u8], ids: &[u64]) -> String {
    let mut text = String::from_utf8_lossy(bytes).into_owned();
    if name == "Document.xml" {
        let mut out = String::with_capacity(text.len());
        let mut stamp = false;
        for line in text.lines() {
            let l = line.trim_start();
            if l.starts_with("<Property name=\"CreationDate\"")
                || l.starts_with("<Property name=\"LastModifiedDate\"")
            {
                stamp = true;
            } else if stamp && l.starts_with("<String value=") {
                out.push_str("<String value=\"(timestamp)\"/>\n");
                stamp = false;
                continue;
            }
            if l.starts_with("<Uuid value=") {
                out.push_str("<Uuid value=\"(uid)\"/>\n");
                continue;
            }
            out.push_str(line);
            out.push('\n');
        }
        text = out;
    }
    for (k, id) in ids.iter().enumerate() {
        text = text.replace(&format!(" id=\"{id}\""), &format!(" id=\"#{k}\""));
        for sign in ["", "-"] {
            let tag = format!(":H{sign}{id:x}");
            let mut out = String::with_capacity(text.len());
            let mut rest = text.as_str();
            while let Some(at) = rest.find(&tag) {
                let after = &rest[at + tag.len()..];
                out.push_str(&rest[..at]);
                if after.starts_with(|c: char| c.is_ascii_hexdigit()) {
                    out.push_str(&tag);
                } else {
                    out.push_str(&format!(":H{sign}#{k}"));
                }
                rest = after;
            }
            out.push_str(rest);
            text = out;
        }
    }
    // a numbered element-map line: `count kind n id flag ;names` (fourth field)
    text.lines()
        .map(|line| {
            let fields: Vec<&str> = line.splitn(6, ' ').collect();
            match fields.as_slice() {
                [a, b, c, id, e, rest]
                    if [a, b, c, e].iter().all(|f| f.parse::<u64>().is_ok())
                        && rest.starts_with(';') =>
                {
                    let id = id
                        .parse::<u64>()
                        .ok()
                        .and_then(|n| ids.iter().position(|i| *i == n))
                        .map_or_else(|| (*id).to_owned(), |k| format!("#{k}"));
                    format!("{a} {b} {c} {id} {e} {rest}\n")
                }
                _ => format!("{line}\n"),
            }
        })
        .collect()
}

fn normalised(fcstd: &Path) -> BTreeMap<String, String> {
    let all = entries(fcstd);
    let document = String::from_utf8_lossy(all.get("Document.xml").expect("Document.xml"));
    let ids = object_ids(&document);
    assert!(!ids.is_empty(), "no objects in the document");
    all.iter()
        .map(|(name, bytes)| (name.clone(), normalise(name, bytes, &ids)))
        .collect()
}

#[test]
fn the_cube_drawing_checks_clean() {
    let r = check(SOURCE, &Lexicon::base().expect("lexicon"));
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(r.unpredicted(), 0);
    assert!(r.queries().is_empty());
    let b = r.board();
    assert_eq!(
        (
            b.sheets().len(),
            b.view_groups().len(),
            b.views().len(),
            b.dimensions().len(),
            b.exports().len()
        ),
        (1, 1, 3, 2, 1)
    );
    // one group, its three items the views, the front the anchor
    let group = b.view_group(b.view_groups()[0]).expect("the group");
    let items: Vec<&str> = group
        .items()
        .iter()
        .filter_map(|v| b.view(*v).map(|v| v.name()))
        .collect();
    assert_eq!(
        items,
        ["cube-views.front", "cube-views.top", "cube-views.right"]
    );
}

#[test]
fn the_cube_drawing_builds_with_its_dimensions_read_from_the_kernel_and_regenerates_byte_stable() {
    let (o, first) = built("cube-drawing-1");
    // the cube: predicted, and the kernel agreed
    let [cube] = o.features() else {
        panic!("{:?}", o.features());
    };
    let e = cube.facts.euler;
    assert_eq!(
        (
            cube.label.as_str(),
            cube.source,
            (e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus)
        ),
        ("cube", Source::Predicted, (8, 12, 6, 6, 1, 0))
    );
    let k = o.kernel().expect("kernel facts");
    assert!((k.volume - 125_000.0).abs() < 1e-6, "{}", k.volume);
    // both dimensions: the board's own number, and the kernel's, 50
    let dims: Vec<Dimensioned> = o
        .dimensions()
        .iter()
        .map(|d| {
            (
                d.name.as_str(),
                d.view.as_str(),
                d.kind,
                d.predicted,
                d.measured,
            )
        })
        .collect();
    assert_eq!(
        dims,
        [
            (
                "width",
                "cube-views.front",
                "distance-x",
                Some(50.0),
                Some(50.0)
            ),
            (
                "height",
                "cube-views.right",
                "distance-y",
                Some(50.0),
                Some(50.0)
            ),
        ]
    );
    // the DXF, headless
    let [x] = o.exports() else {
        panic!("{:?}", o.exports());
    };
    assert_eq!(
        (x.format, x.path.as_str(), x.executor),
        ("dxf", "cube-drawing.dxf", Executor::Headless)
    );
    eprintln!("cube {:?}", cube.facts);
    for d in o.dimensions() {
        eprintln!("dimension {d:?}");
    }
    eprintln!("export {x:?}");

    // the same source again, in another directory: the same document and DXF
    let (_, second) = built("cube-drawing-2");
    let (a, b) = (
        normalised(&first.join("Part.FCStd")),
        normalised(&second.join("Part.FCStd")),
    );
    assert_eq!(
        a.keys().collect::<Vec<_>>(),
        b.keys().collect::<Vec<_>>(),
        "the document's entries"
    );
    for (name, text) in &a {
        assert_eq!(Some(text), b.get(name), "{name} differs between builds");
    }
    let dxf = |d: &Path| std::fs::read(d.join("cube-drawing.dxf")).expect("the DXF");
    assert_eq!(dxf(&first), dxf(&second), "the DXF differs between builds");
    eprintln!(
        "byte-stable: {} entries of the document and {} bytes of DXF",
        a.len(),
        dxf(&first).len()
    );
    // and the comparison has teeth: a 60 mm cube is another document
    let other = dir("cube-drawing-60");
    let o = build(&SOURCE.replace("50 mm", "60 mm"), &other);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert_ne!(normalised(&other.join("Part.FCStd")), a);
    assert_ne!(dxf(&other), dxf(&first));
}
