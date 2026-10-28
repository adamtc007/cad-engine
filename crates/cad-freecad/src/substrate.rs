//! The substrate a run stands on, and whether it is the one pinned (V&S
//! "Substrate change detection", the runtime schema level). The lowering
//! creates a fixed set of FreeCAD object types and sets a fixed set of their
//! properties ([`RECIPES`]); what the installed binary exposes for those types
//! (`PropertiesList`, each property's type, an enumeration's values) is probed
//! once per FreeCAD version and cached under `~/.cache/cad-engine/`. A schema
//! is pinned per version under `substrate/<version>.json` in the repository,
//! committed, and changed only by a reviewed diff, as the public-API
//! baselines are. A run whose live schema differs from the pinned one for a
//! type its document touches, in a property the lowering sets, is refused
//! (`SubstrateDrift`), naming each difference; a version with no pinned schema
//! is refused the same way. A difference in a property the lowering does not
//! set is chain-level: reported in the build's header, never a refusal (two
//! hashes per target, ruled on cad-ref-007). The
//! probe's Python is transport: it creates each type, reads, and writes JSON.
//! FreeCAD is named here only (rule 8).

use crate::run::{RunError, facts_of, freecadcmd, run_headless};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Every object type the lowering creates, with the properties it sets on
/// it: the recipes the emitter follows (V&S Appendix A, object recipes).
/// `scripts/substrate-map.py` reads this table to hash each recipe against
/// FreeCAD's App-side source; the emitter's every creation and property is in
/// it (checked by the test below on every example's script).
pub(crate) const RECIPES: &[(&str, &[&str])] = &[
    ("PartDesign::Body", &["Tip", "BaseFeature"]),
    (
        "Sketcher::SketchObject",
        &["AttachmentSupport", "MapMode", "AttachmentOffset"],
    ),
    ("PartDesign::Line", &["MapMode", "Placement"]),
    ("PartDesign::Plane", &["MapMode", "Placement"]),
    ("PartDesign::Pad", &["Profile", "Length"]),
    (
        "PartDesign::Pocket",
        &["Profile", "Type", "Length", "UpToFace"],
    ),
    (
        "PartDesign::Revolution",
        &["Profile", "ReferenceAxis", "Angle"],
    ),
    ("PartDesign::Groove", &["Profile", "ReferenceAxis", "Angle"]),
    ("Part::MultiFuse", &["Shapes", "Refine"]),
    ("Part::Cut", &["Base", "Tool", "Refine"]),
    // an import (T4.3): the shape `Part.read` gives, set on a plain feature
    ("Part::Feature", &["Shape"]),
    ("Part::MultiCommon", &["Shapes", "Refine"]),
    ("PartDesign::Fillet", &["Base", "Radius"]),
    ("PartDesign::Chamfer", &["Base", "Size"]),
    (
        "PartDesign::LinearPattern",
        &["Originals", "Direction", "Mode", "Offset", "Occurrences"],
    ),
    (
        "PartDesign::PolarPattern",
        &["Originals", "Axis", "Angle", "Occurrences"],
    ),
    (
        "PartDesign::MultiTransform",
        &["Originals", "Transformations"],
    ),
    ("TechDraw::DrawPage", &["Template"]),
    ("TechDraw::DrawSVGTemplate", &["Template", "EditableTexts"]),
    (
        "TechDraw::DrawProjGroup",
        &["Source", "ProjectionType", "ScaleType", "Scale", "X", "Y"],
    ),
    (
        "TechDraw::DrawProjGroupItem",
        &["Label", "Direction", "XDirection"],
    ),
    (
        "TechDraw::DrawViewPart",
        &[
            "Source",
            "Direction",
            "XDirection",
            "ScaleType",
            "Scale",
            "X",
            "Y",
        ],
    ),
    (
        "TechDraw::DrawViewSection",
        &[
            "BaseView",
            "SectionNormal",
            "SectionOrigin",
            "SectionDirection",
            "Source",
            "Direction",
            "XDirection",
            "ScaleType",
            "Scale",
            "X",
            "Y",
        ],
    ),
    (
        "TechDraw::DrawViewDimension",
        &[
            "Type",
            "MeasureType",
            "References2D",
            "References3D",
            "FormatSpec",
            "Arbitrary",
            "X",
            "Y",
        ],
    ),
    // an assembly (T3.1): a link per instance, to a part's body in its own
    // document or to a placeholder's envelope
    ("App::Link", &["LinkedObject", "Placement"]),
    // the container an assembly holds its links in (T3.4): what a link to it
    // as a sub-assembly is to
    ("App::LinkGroup", &["ElementList"]),
    // an assembly drawing (T3.4): balloons on instances, and the bill of
    // materials as a sheet of cells drawn as a table
    (
        "TechDraw::DrawViewBalloon",
        &[
            "SourceView",
            "OriginX",
            "OriginY",
            "Text",
            "X",
            "Y",
            "BubbleShape",
        ],
    ),
    ("Spreadsheet::Sheet", &["cells", "columnWidths"]),
    (
        "TechDraw::DrawViewSpreadsheet",
        &["Source", "CellEnd", "ScaleType", "Scale", "X", "Y"],
    ),
    ("Part::Box", &["Length", "Width", "Height"]),
    ("Part::Cylinder", &["Radius", "Height"]),
];

/// The substrate a run stands on: the FreeCAD version and revision, the OCCT
/// it was built with, and two hashes over the lowering's types: `set_hash`
/// over the properties the lowering sets (their types and enumeration values),
/// whose drift stops a build, and `schema`, the chain hash, over every
/// property the types have, whose drift is reported only; `pinned` names the
/// pinned schema compared, if there is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Substrate {
    pub freecad: String,
    pub revision: String,
    pub occt: String,
    pub set_hash: String,
    pub schema: String,
    pub pinned: Option<PathBuf>,
}

/// One type's schema: each property, by name, as `type` or `type [a, b]`
/// (an enumeration and its values).
type Schema = BTreeMap<String, BTreeMap<String, String>>;

struct Live {
    freecad: String,
    revision: String,
    occt: String,
    types: Schema,
}

pub(crate) fn cache_dir() -> PathBuf {
    std::env::var_os("CAD_CACHE")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache/cad-engine")))
        .unwrap_or_else(|| PathBuf::from(".cache/cad-engine"))
}

/// The pins, compiled in (cad-core-006 ruling 4): each pinned schema by its
/// file name under `substrate/`, and the engine's own FreeCAD settings. A
/// binary carries what it was built with and reads nothing of the machine it
/// was built on.
const PINS: [(&str, &[u8]); 3] = [
    (
        "1.1.4.json",
        include_bytes!("../../../substrate/1.1.4.json"),
    ),
    (
        "headless-user.cfg",
        include_bytes!("../../../substrate/headless-user.cfg"),
    ),
    (
        "headless-system.cfg",
        include_bytes!("../../../substrate/headless-system.cfg"),
    ),
];

/// The development override: `CAD_SUBSTRATE_DIR` names a directory whose
/// files are read in place of the compiled pins (a schema being reviewed
/// before it is committed). Unset in a release.
fn override_dir() -> Option<PathBuf> {
    std::env::var_os("CAD_SUBSTRATE_DIR").map(PathBuf::from)
}

/// A pinned file by its name under `substrate/`: where it is said to be (the
/// override's file, or `substrate/<name>` for one compiled in) and its bytes.
/// Under the override a schema is the override's alone (one it lacks is not
/// pinned, so a missing pin can be tested); the settings fall back to the
/// compiled-in ones.
pub(crate) fn pinned(name: &str) -> Option<(PathBuf, Vec<u8>)> {
    let compiled = || {
        PINS.iter()
            .find(|(n, _)| *n == name)
            .map(|(n, b)| (Path::new("substrate").join(n), b.to_vec()))
    };
    match override_dir() {
        Some(dir) => {
            let path = dir.join(name);
            match std::fs::read(&path) {
                Ok(bytes) => Some((std::fs::canonicalize(&path).unwrap_or(path), bytes)),
                Err(_) if name.ends_with(".json") => None,
                Err(_) => compiled(),
            }
        }
        None => compiled(),
    }
}

/// The headless binary as a file: its path, size and modification time,
/// which name a version without starting it.
fn fingerprint() -> Option<String> {
    let bin = PathBuf::from(freecadcmd());
    let real = std::fs::canonicalize(&bin).ok()?;
    let meta = std::fs::metadata(&real).ok()?;
    let mtime = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some(format!("{}|{}|{mtime}", real.display(), meta.len()))
}

/// The probe: create each of the lowering's types in an empty document and
/// write what it exposes, with the version and OCCT, as JSON.
fn probe_script(to: &Path, facts: &Path) -> String {
    let types: Vec<String> = RECIPES.iter().map(|(t, _)| format!("{t:?}")).collect();
    format!(
        r#"import FreeCAD as App, Part, json
doc = App.newDocument('probe')
out = {{}}
for t in [{types}]:
    o = doc.addObject(t, 'probe')
    props = {{}}
    for p in o.PropertiesList:
        k = o.getTypeIdOfProperty(p)
        if k == 'App::PropertyEnumeration':
            k = k + ' [' + ', '.join(o.getEnumerationsOfProperty(p) or []) + ']'
        props[p] = k
    out[t] = props
    doc.removeObject(o.Name)
v = App.Version()
json.dump({{'freecad': '.'.join(v[0:3]), 'revision': v[3], 'occt': Part.OCC_VERSION, 'types': out}}, open({to:?}, 'w'), indent=1, sort_keys=True)
open({facts:?}, 'w').write('RESULT done=True\n')
"#,
        types = types.join(", "),
        to = to.to_string_lossy(),
        facts = facts.to_string_lossy()
    )
}

fn read_schema_file(path: &Path) -> Result<Live, RunError> {
    read_schema(path, &std::fs::read(path).map_err(RunError::Io)?)
}

fn read_schema(path: &Path, text: &[u8]) -> Result<Live, RunError> {
    let v: Value = serde_json::from_slice(text)
        .map_err(|e| RunError::Incomplete(format!("{}: {e}", path.display())))?;
    let s = |k: &str| {
        v.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let types = v
        .get("types")
        .and_then(Value::as_object)
        .map(|o| {
            o.iter()
                .map(|(t, props)| {
                    let props = props
                        .as_object()
                        .map(|p| {
                            p.iter()
                                .map(|(n, k)| {
                                    (n.clone(), k.as_str().unwrap_or_default().to_owned())
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    (t.clone(), props)
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(Live {
        freecad: s("freecad"),
        revision: s("revision"),
        occt: s("occt"),
        types,
    })
}

/// The installed binary's schema: from the cache if this binary was probed
/// before for every type the lowering makes, else probed now, once, and cached (`schema-<version>.json`, and the
/// binary's fingerprint against its version in `substrate-index.txt`).
fn live() -> Result<Live, RunError> {
    let dir = cache_dir();
    let index = dir.join("substrate-index.txt");
    let print = fingerprint();
    if let Some(print) = &print {
        let known = std::fs::read_to_string(&index).unwrap_or_default();
        let version = known
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .find(|(p, _)| p == print)
            .map(|(_, v)| v.to_owned());
        if let Some(v) = version {
            let cached = dir.join(format!("schema-{v}.json"));
            // a cache probed before the lowering made a type it makes now is
            // probed again (T3.1 added the assembly's types)
            if let Ok(live) = read_schema_file(&cached)
                && RECIPES.iter().all(|(t, _)| live.types.contains_key(*t))
            {
                return Ok(live);
            }
        }
    }
    std::fs::create_dir_all(&dir).map_err(RunError::Io)?;
    let nonce = format!(
        "{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default()
    );
    let tmp = dir.join(format!("probe-{nonce}.json"));
    let script = dir.join(format!("probe-{nonce}.py"));
    std::fs::write(&script, probe_script(&tmp, &facts_of(&script))).map_err(RunError::Io)?;
    let ran = run_headless(&script);
    let _ = std::fs::remove_file(&script);
    ran?;
    let live = read_schema_file(&tmp)?;
    // written whole, then renamed: a build beside this one reads all or nothing
    let cached = dir.join(format!("schema-{}.json", live.freecad));
    std::fs::rename(&tmp, &cached).map_err(RunError::Io)?;
    if let Some(print) = print {
        let mut known = std::fs::read_to_string(&index).unwrap_or_default();
        known.push_str(&format!("{print}\t{}\n", live.freecad));
        let index_tmp = dir.join(format!("index-{nonce}.txt"));
        std::fs::write(&index_tmp, known).map_err(RunError::Io)?;
        std::fs::rename(&index_tmp, &index).map_err(RunError::Io)?;
    }
    Ok(live)
}

/// A schema as lines, one per property: what is hashed and compared.
fn lines(types: &Schema, only: Option<&str>) -> Vec<String> {
    types
        .iter()
        .filter(|(t, _)| only.is_none_or(|o| o == t.as_str()))
        .flat_map(|(t, props)| props.iter().map(move |(p, k)| format!("{t}|{p}|{k}")))
        .collect()
}

/// FNV-1a, 64 bits, as hex: a stable name for a schema, not a seal.
fn hash(lines: &[String]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in lines.join("\n").bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// The properties the lowering sets on a type.
fn sets(t: &str) -> &'static [&'static str] {
    RECIPES
        .iter()
        .find(|(r, _)| *r == t)
        .map(|(_, p)| *p)
        .unwrap_or_default()
}

/// The set lines: one per property the lowering sets, with its type or
/// enumeration in the schema (`absent` where there is none): what the set hash
/// is over.
fn set_lines(types: &Schema) -> Vec<String> {
    RECIPES
        .iter()
        .flat_map(|(t, props)| {
            let have = types.get(*t);
            props.iter().map(move |p| {
                let k = have
                    .and_then(|h| h.get(*p))
                    .map_or("absent", String::as_str);
                format!("{t}|{p}|{k}")
            })
        })
        .collect()
}

/// What differs between the live schema and the pinned one, on two levels.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Drift {
    /// In a property the lowering sets, or a whole type: stops a build.
    pub(crate) set: Vec<String>,
    /// In any other property along the type's chain: reported, never a refusal.
    pub(crate) chain: Vec<String>,
}

/// What differs, type by type, between the live schema and the pinned one
/// for the types named: each property gone, come, or of another type or
/// enumeration, by whether the lowering sets it.
fn drift(live: &Schema, pinned: &Schema, types: &[&str]) -> Drift {
    let mut out = Drift::default();
    for t in types {
        match (live.get(*t), pinned.get(*t)) {
            (None, None) => {}
            (Some(_), None) => out.set.push(format!("{t}: not in the pinned schema")),
            (None, Some(_)) => out.set.push(format!("{t}: not in the installed binary")),
            (Some(l), Some(p)) => {
                let mut note = |name: &str, what: String| {
                    if sets(t).contains(&name) {
                        out.set.push(what);
                    } else {
                        out.chain.push(what);
                    }
                };
                for (name, k) in p {
                    match l.get(name) {
                        None => note(name, format!("{t}.{name}: gone (was {k})")),
                        Some(lk) if lk != k => {
                            note(name, format!("{t}.{name}: {lk} (pinned {k})"));
                        }
                        Some(_) => {}
                    }
                }
                for (name, k) in l {
                    if !p.contains_key(name) {
                        note(name, format!("{t}.{name}: new ({k})"));
                    }
                }
            }
        }
    }
    out
}

/// The types a script touches: each recipe's type it creates, by name, and a
/// projection group's items, which the group adds.
pub(crate) fn touched(py: &str) -> Vec<&'static str> {
    RECIPES
        .iter()
        .map(|(t, _)| *t)
        .filter(|t| match *t {
            "TechDraw::DrawProjGroupItem" => py.contains(".addProjection("),
            t => py.contains(&format!("'{t}'")),
        })
        .collect()
}

/// The substrate the installed binary is, compared with its pinned schema
/// for `types`: the facts, and the drift (empty when it is the one pinned).
/// A version with no pinned schema drifts by that alone, at the set level.
pub(crate) fn check(types: &[&str]) -> Result<(Substrate, Drift), RunError> {
    let live = live()?;
    let name = format!("{}.json", live.freecad);
    let found = pinned(&name);
    // a property the lowering sets that the binary does not have is drift
    // whatever is pinned
    let unset = types.iter().flat_map(|t| {
        let props = sets(t);
        let have = live.types.get(*t);
        props
            .iter()
            .filter(move |p| have.is_none_or(|h| !h.contains_key(**p)))
            .map(move |p| {
                format!("{t}.{p}: the lowering sets it and the binary has no such property")
            })
    });
    let unset: Vec<String> = unset.collect();
    let (pinned, mut drifted) = match found {
        Some((path, bytes)) => {
            let pinned = read_schema(&path, &bytes)?;
            let d = drift(&live.types, &pinned.types, types);
            (Some(path), d)
        }
        None => (
            None,
            Drift {
                set: vec![format!(
                    "FreeCAD {} has no pinned schema (substrate/{name})",
                    live.freecad
                )],
                chain: Vec::new(),
            },
        ),
    };
    drifted.set.extend(unset);
    Ok((
        Substrate {
            set_hash: hash(&set_lines(&live.types)),
            schema: hash(&lines(&live.types, None)),
            freecad: live.freecad,
            revision: live.revision,
            occt: live.occt,
            pinned,
        },
        drifted,
    ))
}

/// The installed kernel's version, from the substrate probe (cached per
/// binary): what a conformance report is named by, whether or not any build
/// reached the kernel (cad-core-006 ruling 7).
pub fn kernel_version() -> Result<String, RunError> {
    live().map(|l| l.freecad)
}

/// The installed FreeCAD as a substrate: its version, revision, OCCT and
/// schema hash, probed once per version; and, with `pin`, its live schema
/// written as the pinned one for review, into `CAD_SUBSTRATE_DIR` or else
/// `substrate/` under the working directory (the repository's, where the
/// example is run); it is compiled in by the next build.
pub fn substrate(pin: bool) -> Result<Substrate, RunError> {
    let (mut s, _) = check(&[])?;
    if pin {
        let dir = override_dir().unwrap_or_else(|| PathBuf::from("substrate"));
        let from = cache_dir().join(format!("schema-{}.json", s.freecad));
        let to = dir.join(format!("{}.json", s.freecad));
        std::fs::create_dir_all(&dir).map_err(RunError::Io)?;
        std::fs::copy(&from, &to).map_err(RunError::Io)?;
        s.pinned = Some(to);
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pins are compiled in (cad-core-006 ruling 4): each is the
    /// committed file, byte for byte, and named as `substrate/<name>`.
    #[test]
    fn the_pins_are_compiled_in_as_committed() {
        for (name, bytes) in PINS {
            let file = std::fs::read(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../substrate")
                    .join(name),
            )
            .unwrap();
            assert_eq!(bytes, file.as_slice(), "{name}");
        }
        if override_dir().is_none() {
            let (path, bytes) = pinned("1.1.4.json").unwrap();
            assert_eq!(path, Path::new("substrate/1.1.4.json"));
            assert_eq!(bytes.as_slice(), PINS[0].1);
            assert!(pinned("26.3.json").is_none());
        }
    }

    fn schema(rows: &[(&str, &str, &str)]) -> Schema {
        let mut s = Schema::new();
        for (t, p, k) in rows {
            s.entry((*t).to_owned())
                .or_default()
                .insert((*p).to_owned(), (*k).to_owned());
        }
        s
    }

    /// A property gone, come, or retyped, or an enumeration's values moved,
    /// is drift for a type the document touches, and nothing for one it does not.
    #[test]
    fn drift_names_each_property_that_moved_on_a_touched_type() {
        let pinned = schema(&[
            (
                "PartDesign::Pocket",
                "Type",
                "App::PropertyEnumeration [Length, ThroughAll]",
            ),
            ("PartDesign::Pocket", "Length", "App::PropertyLength"),
            ("TechDraw::DrawPage", "Template", "App::PropertyLink"),
        ]);
        let live = schema(&[
            (
                "PartDesign::Pocket",
                "Type",
                "App::PropertyEnumeration [Length, Through]",
            ),
            ("PartDesign::Pocket", "Depth", "App::PropertyLength"),
            ("TechDraw::DrawPage", "Template", "App::PropertyLinkSub"),
        ]);
        assert_eq!(
            drift(&pinned, &pinned, &["PartDesign::Pocket"]),
            Drift::default()
        );
        // the lowering sets Type and Length: their drift stops a build; Depth
        // is on the chain and the lowering never sets it: reported only
        let d = drift(&live, &pinned, &["PartDesign::Pocket"]);
        assert_eq!(
            d.set,
            [
                "PartDesign::Pocket.Length: gone (was App::PropertyLength)",
                "PartDesign::Pocket.Type: App::PropertyEnumeration [Length, Through] (pinned App::PropertyEnumeration [Length, ThroughAll])",
            ]
        );
        assert_eq!(
            d.chain,
            ["PartDesign::Pocket.Depth: new (App::PropertyLength)"]
        );
        let page = drift(&live, &pinned, &["TechDraw::DrawPage"]);
        assert_eq!((page.set.len(), page.chain.len()), (1, 0));
        assert_ne!(hash(&lines(&live, None)), hash(&lines(&pinned, None)));
    }

    /// The set hash is over the properties the lowering sets and nothing else:
    /// a property on the chain that it does not set moves the chain hash alone;
    /// one it sets, or its type, or an enumeration's values, moves both.
    #[test]
    fn the_set_hash_moves_with_what_the_lowering_sets_and_the_chain_hash_with_all() {
        let base = schema(&[
            ("PartDesign::Pad", "Length", "App::PropertyLength"),
            ("PartDesign::Pad", "Refine", "App::PropertyBool"),
        ]);
        let mut aside = base.clone();
        aside
            .get_mut("PartDesign::Pad")
            .expect("pad")
            .insert("Refine2".to_owned(), "App::PropertyBool".to_owned());
        assert_eq!(hash(&set_lines(&base)), hash(&set_lines(&aside)));
        assert_ne!(hash(&lines(&base, None)), hash(&lines(&aside, None)));
        let mut set = base.clone();
        set.get_mut("PartDesign::Pad")
            .expect("pad")
            .insert("Length".to_owned(), "App::PropertyDistance".to_owned());
        assert_ne!(hash(&set_lines(&base)), hash(&set_lines(&set)));
        assert_ne!(hash(&lines(&base, None)), hash(&lines(&set, None)));
        // a property the lowering sets that is not there is its own line
        assert!(set_lines(&base).contains(&"PartDesign::Pad|Profile|absent".to_owned()));
    }

    #[test]
    fn a_script_touches_the_types_it_creates() {
        let py = "f = body.newObject('PartDesign::Pad', 'block')\nv = doc.getObject('g').addProjection('Top')\n";
        assert_eq!(
            touched(py),
            ["PartDesign::Pad", "TechDraw::DrawProjGroupItem"]
        );
    }

    /// The table is the emitter's: every type a script of the examples creates
    /// and every property it sets on one is in it.
    #[test]
    fn every_creation_and_property_the_emitter_writes_is_in_the_recipes() {
        let lexicon = cad_vocab::api::lexicon::Lexicon::base().expect("lexicon");
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let mut seen = 0;
        for entry in std::fs::read_dir(dir).expect("examples") {
            let path = entry.expect("entry").path();
            if path.extension().is_none_or(|e| e != "cad") {
                continue;
            }
            let src = std::fs::read_to_string(&path).expect("source");
            let r = cad_vocab::api::check::check(&src, &lexicon);
            let Ok(body) = cad_lower::api::lower::lower(r.board(), r.program()) else {
                continue;
            };
            let py = crate::emit::body_to_python(&body, "/tmp/x.FCStd", "/tmp/x.step");
            let building = py.split("def R(").next().unwrap_or_default();
            // each variable bound to the type it was made as, then its properties
            let mut bound: BTreeMap<String, String> = BTreeMap::new();
            bound.insert("body".into(), "PartDesign::Body".into());
            for line in building.lines() {
                let Some((var, rhs)) = line.split_once(" = ") else {
                    continue;
                };
                let made = rhs
                    .split(['\'', '"'])
                    .nth(1)
                    .filter(|_| rhs.contains("addObject(") || rhs.contains("newObject("));
                if let Some(t) = made {
                    assert!(
                        RECIPES.iter().any(|(r, _)| *r == t),
                        "{}: {t} is not in the recipes",
                        path.display()
                    );
                    bound.insert(var.to_owned(), t.to_owned());
                    continue;
                }
                if rhs.contains(".addProjection(") {
                    bound.insert(var.to_owned(), "TechDraw::DrawProjGroupItem".into());
                    continue;
                }
                if let Some((v, prop)) = var.split_once('.')
                    && let Some(t) = bound.get(v)
                {
                    let props = RECIPES
                        .iter()
                        .find(|(r, _)| r == t)
                        .map(|(_, p)| *p)
                        .unwrap_or_default();
                    assert!(
                        props.contains(&prop),
                        "{}: {t}.{prop} is not in the recipes",
                        path.display()
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen > 50, "{seen}");
    }
}
