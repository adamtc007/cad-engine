//! An assembly's build (T3.1; ruling 7 on cad-asm-000). Each part it names is
//! checked and built from its own file as its own design, into a directory of
//! its own under the build's (`parts::part_dir`); then the assembly is checked
//! again with what those builds recorded, and only that is on its board. A part
//! whose own build is Partial makes the assembly Partial; one that failed makes
//! it Failed, with that build's failures.
//!
//! A part file that names parts of its own is a sub-assembly (T3.4;
//! cad-asm-001 ruling 6): it is built the same way, as an assembly of its
//! own, into its own directory, and comes onto this board as one unit with
//! what its build recorded: its envelope, its made parts' volume, how many
//! instances it holds, its mobility, and the interfaces it exposes outward,
//! placed where its instances are. Its mates are not solved again here, and
//! its instances are not addressable from above.

use cad_board::api::core::Ops;
use std::collections::BTreeMap;
use std::path::Path;

use std::collections::BTreeSet;
use std::path::PathBuf;

use cad_board::api::ledger::KernelProfile;
use cad_board::api::{
    assembly::{
        BomId, BoundingBox, InstanceId, InterfaceGeometry, InterfaceKind, MassFacts, MateId,
        NECESSARY_NOT_SUFFICIENT, PartSource,
    },
    board::{Board, BoardError},
    drawing::{BalloonFact, BalloonId, BomTableId, DimensionFact, DimensionId, SheetId, ViewId},
    select::Resolution,
    shape::Curve,
};
use cad_document::api::assembly::{Assembly, BODY, CONTAINER, LinkTarget, PartDocument};
use cad_document::api::kernel::NOT_EMITTED;
use cad_document::api::kernel::{Report, RunError};
use cad_lower::api::assembly::lower_assembly;
use cad_lower::api::kernel::{dimension_value, view_geometry};
use cad_vocab::api::{
    check::{
        Choose, Known, Offers, Parts, Problem, ProblemKind, Report as Checked, Views, check,
        check_assembly, check_assembly_drawn, check_on,
    },
    lexicon::Lexicon,
    read::{Loc, Token, TokenKind},
};

use crate::build::{bounds, failed, is_gap_refusal, legal_moves, substrate_facts, write_exports};
use crate::outcome::{
    AssemblyDofFacts, AssemblyFacts, BalloonFacts, ExportFacts, Failure, InstanceDofFacts,
    InstanceFacts, InterferenceFacts, KernelFacts, LivenessFacts, MateFacts, Outcome, Status,
    TableFacts, TravelFacts, dimensions, interfaces,
};
use crate::parts::{part_dir, part_facts, sub_facts};
use crate::rehearse::rehearse;
use crate::support;
use cad_document::api::kernel::Kernel;

pub(crate) fn build(
    source: &str,
    first: &Checked,
    lexicon: &Lexicon,
    base: &Path,
    kernel: &dyn Kernel,
    out_dir: &Path,
    built_within: crate::options::Within<'_>,
) -> Outcome {
    let crate::options::Within { budget, options } = built_within;
    // each part's own file, read and checked once, however many parts are
    // made from it: the interfaces it declares are what the mates are
    // checked against before anything is built (Law 5)
    let Read {
        sources,
        offers,
        assemblies,
        mut failures,
    } = read_parts(first, lexicon, base, &[]);
    if failures.is_empty() {
        let rep = names_taken(first, &sources).into_iter().fold(
            check_assembly(source, lexicon, &Parts::new(), &offers),
            Checked::with_problem,
        );
        let errors = check_errors(&rep);
        if !errors.is_empty() {
            return failed(rep, vec![Failure::Check(errors)], 1);
        }
    }
    let mut parts = Parts::new();
    let mut built: BTreeMap<&str, Status> = BTreeMap::new();
    let mut part_liveness = LivenessFacts::default();
    let mut rehearsals = Vec::new();
    // a sub-assembly's own open questions, its tbd parts among them, listed
    // in the parent nested under the name it is known by (`headstock.spindle`,
    // cad-asm-004 ruling 6), at the `part` word that brings it in
    let mut nested: Vec<cad_vocab::api::check::QueryItem> = Vec::new();
    // each part file's own tree, for the outline to graft under its part
    let mut trees = Vec::new();
    // the body each part's history ends in, which its instances link
    let mut finished: BTreeMap<&str, String> = BTreeMap::new();
    // each part's own steps with their records, a sub-assembly's parts'
    // under its name (cad-core-009 ruling 1)
    let mut part_features: Vec<(String, crate::outcome::FeatureFacts)> = Vec::new();
    for pf in first.part_files() {
        let Some(src) = sources.get(pf.file()) else {
            continue;
        };
        if built.contains_key(pf.file()) {
            continue;
        }
        let failure = |why: String, its_own: Vec<Failure>| Failure::Part {
            name: pf.name().to_owned(),
            file: pf.file().to_owned(),
            why,
            failures: its_own,
        };
        // a part's choice points are settled in its own build, never across
        // the sub-assembly boundary; the budget is the whole build's
        let sub = assemblies.contains(pf.file());
        // the part's own libraries, read beside its own file
        let at = base.join(pf.file());
        let own_base = at.parent().unwrap_or(base);
        let mut own = check(src, lexicon);
        let own_lexicon = crate::library::with_libraries(&own, own_base);
        let own_lexicon = own_lexicon.as_ref().unwrap_or(lexicon);
        own = check(src, own_lexicon);
        finished.insert(
            pf.file(),
            cad_lower::api::lower::finished_body(own.program()),
        );
        let o = if sub {
            // a sub-assembly: built as an assembly of its own, its parts read
            // relative to it
            build(
                src,
                &own,
                own_lexicon,
                own_base,
                kernel,
                &part_dir(out_dir, pf.file()),
                // a sub-assembly's own sheets have no configurations
                crate::options::Within {
                    budget,
                    options: &[],
                },
            )
        } else {
            rehearse(
                src,
                &own,
                own_lexicon,
                Some(pf.file()),
                kernel,
                &part_dir(out_dir, pf.file()),
                budget,
            )
        };
        if let Some(r) = o.rehearsal() {
            rehearsals.push(r.clone());
        }
        if sub {
            nested.extend(
                o.queries()
                    .iter()
                    .map(|q| cad_vocab::api::check::QueryItem {
                        node: format!("{}.{}", pf.name(), q.node),
                        loc: pf.loc(),
                        ..q.clone()
                    }),
            );
        }
        // the part's own liveness, its steps named by the part
        part_liveness =
            part_liveness.with_part(pf.name(), &LivenessFacts::of(&o.board, &o.settled));
        built.insert(pf.file(), o.status());
        trees.push((pf.file().to_owned(), o.tree(pf.name())));
        part_features.extend(
            o.features()
                .iter()
                .map(|f| (pf.name().to_owned(), f.clone())),
        );
        part_features.extend(
            o.part_features()
                .iter()
                .map(|(within, f)| (format!("{}.{within}", pf.name()), f.clone())),
        );
        let facts = if sub {
            sub_facts(&o, src)
        } else {
            part_facts(&o, src)
        };
        match facts {
            Some(facts) => {
                parts.insert(pf.file().to_owned(), facts);
            }
            None if o.status() == Status::Failed => failures.push(failure(
                "its own build failed".to_owned(),
                o.failures().to_vec(),
            )),
            None => failures.push(failure(
                "its own build reported no body".to_owned(),
                Vec::new(),
            )),
        }
    }
    let mut rep = check_assembly(source, lexicon, &parts, &offers);
    let errors = check_errors(&rep);
    if !errors.is_empty() {
        failures.insert(0, Failure::Check(errors));
    }
    if !failures.is_empty() {
        let mut o = failed(rep, failures, 1);
        o.parts = trees;
        o.part_features = part_features;
        return o;
    }
    // the assembly's own document: a link per instance, run in the kernel,
    // and what it reports of each held against the board's prediction
    let mut rounds = 1;
    let mut drawn = Drawn::default();
    let (instances, assembly, kernel_facts) = if rep.board().iter::<InstanceId>().is_empty() {
        (Vec::new(), None, None)
    } else {
        // a part's body in its document, or a sub-assembly's container in its
        let documents: BTreeMap<String, PartDocument> = parts
            .iter()
            .map(|(f, facts)| {
                let dir = part_dir(Path::new(""), f);
                let (document, body) = match facts.assembly {
                    Some(_) => ("Assembly.FCStd", CONTAINER.to_owned()),
                    None => (
                        "Part.FCStd",
                        finished
                            .get(f.as_str())
                            .cloned()
                            .unwrap_or_else(|| BODY.to_owned()),
                    ),
                };
                (
                    f.clone(),
                    PartDocument {
                        document: dir.join(document).to_string_lossy().into_owned(),
                        body,
                    },
                )
            })
            .collect();
        // the assembly's own runs are counted against the build's budget,
        // and an unchanged one answered from its run, as a part's are
        let counted = budget.fork(kernel);
        let run = |checked: &Checked, round: usize| -> Result<(Assembly, Report), Vec<Failure>> {
            let mut asm = lower_assembly(checked.board(), checked.program(), &documents)
                .map_err(|e| vec![Failure::Lower(e)])?;
            // an options table drawn as the bill's is, its rows the engine's
            let tables: Vec<_> = asm
                .drawing
                .options
                .iter()
                .map(|o| cad_lower::api::drawing::options_table(o, options))
                .collect();
            asm.drawing.tables.extend(tables);
            let report = counted.run_assembly(&asm, out_dir).map_err(|e| match e {
                RunError::SubstrateDrift(drift) => vec![Failure::SubstrateDrift(drift)],
                e @ (RunError::Io(_)
                | RunError::Launch(_)
                | RunError::Incomplete(_)
                | RunError::Unsettled(_)
                | RunError::NotOffered(_)) => {
                    vec![Failure::Kernel(format!("round {round}: {e}"))]
                }
            })?;
            Ok((asm, report))
        };
        let (mut asm, mut report) = match run(&rep, 1) {
            Ok(r) => r,
            Err(f) => return failed(rep, f, 1),
        };
        // an assembly drawing (T3.4): once the kernel has drawn the views, the
        // source is checked again with them, so that each balloon is placed
        // on its instance and each dimension between instances' interfaces
        // is resolved in its view; then the document is run again with them
        if !rep.board().iter::<SheetId>().is_empty() {
            let mut views = Views::new();
            for (id, v) in rep
                .board()
                .iter::<ViewId>()
                .into_iter()
                .zip(&asm.drawing.views)
            {
                if let (Some(view), Some(g)) =
                    (rep.board().get(id), view_geometry(&report, &v.name))
                {
                    views.insert(view.name().to_owned(), g);
                }
            }
            rep = check_assembly_drawn(source, lexicon, &parts, &offers, &views);
            let refused = check_errors(&rep);
            if !refused.is_empty() {
                return failed(rep, vec![Failure::Check(refused)], 2);
            }
            rounds = 2;
            (asm, report) = match run(&rep, 2) {
                Ok(r) => r,
                Err(f) => return failed(rep, f, 2),
            };
        }
        match read(rep.board(), &asm, &report) {
            Ok((instances, mut assembly)) => {
                assembly.frames = rep.frames().to_vec();
                // the STEP a kernel wrote of the whole document, read by cad-inspect, is
                // held to the volume it reported (T5.5)
                if let Some(file) = kernel.step_file(out_dir, &asm.name).filter(|f| f.is_file())
                    && let Err(why) = step_holds_assembly(
                        &file,
                        &instances.iter().map(|i| i.volume).collect::<Vec<_>>(),
                    )
                {
                    let f = Failure::StepContradicts {
                        feature: asm.name.clone(),
                        why,
                    };
                    return failed(rep, vec![f], rounds);
                }
                let k = facts_of(&instances, &assembly, &report);
                // each travel's two ends (M4): the board swept there, built
                // under a document of its own (the nominal's is the one the
                // sheets are drawn from), its interference read; first its
                // loops verified there (T8.9): an open one is a failure, and
                // that end is not built
                let mut open = Vec::new();
                for id in rep.board().iter::<InstanceId>() {
                    let Some((name, [from, to])) = rep
                        .board()
                        .get(id)
                        .and_then(|i| Some((i.name().to_owned(), i.travel()?)))
                    else {
                        continue;
                    };
                    let support = support_polygon(rep.board(), id);
                    let carried = carried_by(rep.board(), id);
                    let unit = travel_unit(rep.board(), id);
                    for (end, at) in [("from", from), ("to", to)] {
                        let board_at = rep.board().swept(id, at);
                        if let Ok(b) = &board_at {
                            let gaps = open_loops(b, &name, &format!("{at} {unit}"));
                            if !gaps.is_empty() {
                                open.extend(gaps);
                                continue;
                            }
                        }
                        let mut stood: Option<(Option<MassFacts>, Vec<String>)> = None;
                        let swept = board_at.clone().and_then(|b| {
                            let mut a = lower_assembly(&b, rep.program(), &documents)
                                .map_err(|e| format!("{e:?}"))?;
                            a.name = format!("{}-travel-{name}-{end}", a.name);
                            a.drawing = Default::default();
                            let r = counted
                                .run_assembly(&a, out_dir)
                                .map_err(|e| e.to_string())?;
                            let (insts, f) = read(&b, &a, &r).map_err(|f| format!("{f:?}"))?;
                            // what this freedom carries, where it now stands (§5.9.2)
                            let mine: Vec<&InstanceFacts> =
                                insts.iter().filter(|i| carried.contains(&i.name)).collect();
                            let masses: Vec<MassFacts> =
                                mine.iter().filter_map(|i| i.mass).collect();
                            let massless = mine
                                .iter()
                                .filter(|i| i.mass.is_none() && !i.tbd)
                                .map(|i| i.name.clone())
                                .collect();
                            stood = Some((summed(&masses), massless));
                            Ok(f.interference
                                .into_iter()
                                .filter(|i| i.interferes)
                                .map(|i| (i.a, i.b))
                                .collect())
                        });
                        let (cog, massless) = stood.unwrap_or_default();
                        // the dogs it engages there (the dog row, T7.5b)
                        let engaged = board_at.map(|b| b.engaged_dogs(id)).unwrap_or_default();
                        assembly.travel.push(TravelFacts {
                            instance: name.clone(),
                            at,
                            unit: unit.to_owned(),
                            interferes: swept.clone().unwrap_or_default(),
                            not_swept: swept.err(),
                            support_margin: cog.and_then(|m| {
                                support::margin(&support, [m.centre[0], m.centre[1]])
                            }),
                            carried: cog,
                            carried_massless: massless,
                            support: support.clone(),
                            engaged,
                        });
                    }
                }
                if !open.is_empty() {
                    return failed(rep, open, rounds);
                }
                if !asm.drawing.pages.is_empty() {
                    match read_drawing(rep.board(), &asm, &report, out_dir, kernel) {
                        Ok(d) => drawn = d,
                        Err(f) => return failed(rep, f, rounds),
                    }
                    assembly.balloons = drawn.balloons.clone();
                    assembly.tables = drawn.tables.clone();
                }
                (instances, Some(assembly), Some(k))
            }
            Err(read_failures) => return failed(rep, read_failures, rounds),
        }
    };
    // `Built` means the whole design is built: a part whose own build is
    // Partial, a tbd part, or any other open question makes it Partial
    let partial = built.values().any(|s| *s == Status::Partial);
    let status = if partial || !rep.queries().is_empty() {
        Status::Partial
    } else {
        Status::Built
    };
    let board = drawn.board.take().unwrap_or_else(|| rep.board().clone());
    let mut dims = dimensions(&board);
    for d in &mut dims {
        d.text = drawn
            .texts
            .iter()
            .find(|(n, _)| *n == d.name)
            .map(|(_, t)| t.clone());
        d.label = drawn
            .labels
            .iter()
            .find(|(n, _)| *n == d.name)
            .map(|(_, l)| *l);
    }
    Outcome {
        status,
        failures: Vec::new(),
        legal_moves: legal_moves(&board),
        interfaces: interfaces(&board),
        dimensions: dims,
        exports: drawn.exports,
        queries: rep.queries().iter().cloned().chain(nested).collect(),
        kernel: kernel_facts,
        density: None,
        features: Vec::new(),
        problems: rep
            .problems()
            .iter()
            .cloned()
            .chain(margin_warnings(assembly.as_ref(), source))
            .collect(),
        unpredicted: rep.unpredicted(),
        settled: rep.settled().to_vec(),
        errored: rep.errored().to_vec(),
        board,
        dof: Vec::new(),
        rounds,
        rendered: None,
        topology: None,
        instances,
        assembly,
        rehearsal: crate::rehearse::merged(rehearsals, budget),
        budget: crate::outcome::BudgetFacts::default(),
        parts: trees,
        part_features,
        candidates: Vec::new(),
        liveness: part_liveness,
        variants: Vec::new(),
        statements: Vec::new(),
        brief: Vec::new(),
        judged: None,
        realised: Vec::new(),
        not_emitted: Vec::new(),
    }
}

/// What the kernel drew of an assembly's drawing, read back: the board with
/// each dimension's value and each balloon's reported place recorded, the
/// dimensions' texts and labels, the balloons, and the files written.
#[derive(Default)]
struct Drawn {
    board: Option<Board>,
    texts: Vec<(String, String)>,
    labels: Vec<(String, (f64, f64))>,
    balloons: Vec<BalloonFacts>,
    tables: Vec<TableFacts>,
    exports: Vec<ExportFacts>,
}

/// A sheet of cells as the kernel draws it, `<rect x=… y=… width=… height=…`
/// a cell, `|` between: how far its cells reach across and down, in the
/// sheet of cells' own pixels.
fn cells_extent(cells: &str) -> Option<[f64; 2]> {
    let attr = |cell: &str, name: &str| -> Option<f64> {
        let (_, rest) = cell.split_once(&format!(" {name}=\""))?;
        rest.split_once('"')?.0.parse().ok()
    };
    let mut reach: Option<[f64; 2]> = None;
    for cell in cells.split('|').filter(|c| !c.is_empty()) {
        let (x, y) = (attr(cell, "x")?, attr(cell, "y")?);
        let (w, h) = (attr(cell, "width")?, attr(cell, "height")?);
        let [a, b] = reach.unwrap_or([0.0, 0.0]);
        reach = Some([a.max(x + w), b.max(y + h)]);
    }
    reach
}

/// Two numbers the kernel reported, `x,y`.
fn pair(r: &Report, key: &str) -> Option<[f64; 2]> {
    let (x, y) = r.get(key)?.split_once(',')?;
    Some([x.parse().ok()?, y.parse().ok()?])
}

/// The assembly's drawing as the kernel drew it, held against the board
/// (T3.4): every page, group, view, dimension, balloon and table in a sound
/// state; each group and view where the source placed it; each dimension's
/// value the board's own number; each balloon where the board placed it,
/// showing its item; each file written (DXF headless, SVG and PDF by the GUI's
/// renderer). Every difference is a failure, named.
fn read_drawing(
    board: &Board,
    asm: &Assembly,
    report: &Report,
    out_dir: &Path,
    kernel: &dyn Kernel,
) -> Result<Drawn, Vec<Failure>> {
    let d = &asm.drawing;
    let mut failures = Vec::new();
    let mut board = board.clone();
    let named = d
        .pages
        .iter()
        .map(|p| &p.name)
        .chain(d.groups.iter().map(|g| &g.name))
        .chain(d.views.iter().map(|v| &v.name))
        .chain(d.dims.iter().map(|m| &m.name))
        .chain(d.balloons.iter().map(|b| &b.name))
        .chain(d.tables.iter().map(|t| &t.name))
        .chain(d.marks.iter().map(|m| &m.name));
    // a kernel with no drawing office says so of each object: a typed fact, as a
    // part's sheets are (T5 rulings on cad-core-034-R3, ruling 2), never a failure
    let drafts = kernel.drafts();
    for name in named {
        let state = report
            .get(&format!("drawing.{name}.state"))
            .cloned()
            .unwrap_or_default();
        if state != "ok" && (drafts || state != NOT_EMITTED) {
            failures.push(Failure::Drawing {
                label: name.clone(),
                state,
            });
        }
    }
    if !drafts {
        if failures.is_empty() {
            let exported = write_exports(
                &|| kernel.render_assembly(asm, out_dir),
                kernel.draws(),
                drafts,
                out_dir,
                &board,
            );
            match exported {
                Ok(e) => {
                    return Ok(Drawn {
                        exports: e,
                        board: Some(board),
                        ..Drawn::default()
                    });
                }
                Err(f) => failures.push(f),
            }
        }
        return Err(failures);
    }
    failures.extend(crate::build::marks_read_back(d, report));
    let placed = d
        .views
        .iter()
        .filter(|v| v.in_group.is_none())
        .map(|v| (&v.name, v.x, v.y))
        .chain(d.groups.iter().map(|g| (&g.name, g.x, g.y)));
    for (name, x, y) in placed {
        let at = pair(report, &format!("view.{name}.at"));
        if !at.is_some_and(|[kx, ky]| (kx - x).abs() < 1e-3 && (ky - y).abs() < 1e-3) {
            failures.push(Failure::Drawing {
                label: name.clone(),
                state: format!("it is not where it was placed ({x}, {y}): {at:?}"),
            });
        }
    }
    // the dimensions lowered: those Resolved in their views, in the board's order
    let lowered: Vec<(DimensionId, &cad_document::api::drawing::Dim)> = board
        .iter::<DimensionId>()
        .into_iter()
        .filter(|id| matches!(board.resolution(*id), Some(Resolution::Resolved(_))))
        .zip(&d.dims)
        .collect();
    let mut drawn = Drawn::default();
    for (id, m) in &lowered {
        let Some(name) = board.get(*id).map(|x| x.name().to_owned()) else {
            continue;
        };
        if let Some(t) = report.get(&format!("dim.{}.text", m.name)) {
            drawn.texts.push((name.clone(), t.clone()));
        }
        if let Some([x, y]) = pair(report, &format!("dim.{}.label", m.name)) {
            drawn.labels.push((name.clone(), (x, y)));
        }
        let Some(value) = dimension_value(report, &m.name) else {
            failures.push(Failure::Drawing {
                label: name,
                state: "no value reported".to_owned(),
            });
            continue;
        };
        match board.record_fact(*id, DimensionFact::Value(value)) {
            Ok(()) => {}
            Err(BoardError::DimensionMismatch {
                predicted,
                measured,
                ..
            }) => failures.push(Failure::DimensionMismatch {
                dimension: name,
                predicted,
                reported: measured,
            }),
            Err(e) => failures.push(Failure::Drawing {
                label: name,
                state: format!("{e:?}"),
            }),
        }
    }
    // the balloons lowered: those the board placed, in its order
    let balloons: Vec<(BalloonId, &cad_document::api::drawing::PageBalloon)> = board
        .iter::<BalloonId>()
        .into_iter()
        .filter(|id| board.get(*id).is_some_and(|b| b.placed().is_some()))
        .zip(&d.balloons)
        .collect();
    for (id, b) in balloons {
        let (tip, bubble) = (
            pair(report, &format!("balloon.{}.tip", b.name)),
            pair(report, &format!("balloon.{}.bubble", b.name)),
        );
        let text = report.get(&format!("balloon.{}.text", b.name)).cloned();
        let (Some(tip), Some(bubble)) = (tip, bubble) else {
            failures.push(Failure::Drawing {
                label: b.name.clone(),
                state: "no place reported".to_owned(),
            });
            continue;
        };
        if text.as_deref() != Some(b.text.as_str()) {
            failures.push(Failure::Drawing {
                label: b.name.clone(),
                state: format!("it shows {text:?}, not item {}", b.text),
            });
        }
        if let Err(e) = board.record_fact(id, BalloonFact::Reported { tip, bubble }) {
            failures.push(Failure::Drawing {
                label: b.name.clone(),
                state: format!("it is not where the board placed it: {e:?}"),
            });
            continue;
        }
        if let Some(on) = board.get(id) {
            drawn.balloons.push(BalloonFacts {
                name: on.name().to_owned(),
                view: board
                    .get(on.view())
                    .map(|v| v.name().to_owned())
                    .unwrap_or_default(),
                instance: board
                    .get(on.instance())
                    .map(|i| i.name().to_owned())
                    .unwrap_or_default(),
                item: on.item(),
                tip,
                bubble,
                edge: on.edge().map(|e| e.as_str().to_owned()),
            });
        }
    }
    // the bill tables lowered, in the board's order: each drawn at the size
    // the board predicted, its cells' extent at 96 pixels to the inch and the
    // table's scale (cad-core-021 ruling 2; a kernel that draws its sheets
    // of cells otherwise moves this fact, never the frame fit silently)
    for (id, t) in board.iter::<BomTableId>().into_iter().zip(&d.tables) {
        let name = board
            .get(id)
            .map_or_else(|| t.name.clone(), |x| x.name().to_owned());
        let drawn_mm = report
            .get(&format!("table.{}.cells", t.name))
            .and_then(|c| cells_extent(c))
            .map(|[w, h]| [w * 25.4 / 96.0 * t.scale, h * 25.4 / 96.0 * t.scale]);
        let predicted = board.table_extent(id);
        match (drawn_mm, predicted) {
            (Some(at), Some(p)) if (at[0] - p[0]).abs() < 0.1 && (at[1] - p[1]).abs() < 0.1 => {
                drawn.tables.push(TableFacts {
                    name,
                    sheet: board
                        .get(id)
                        .and_then(|x| board.get(x.sheet()))
                        .map_or_else(|| t.page.clone(), |s| s.name().to_owned()),
                    extent: at,
                });
            }
            (at, p) => failures.push(Failure::Drawing {
                label: name,
                state: format!("the table is drawn {at:?} mm, the board predicted {p:?}"),
            }),
        }
    }
    if failures.is_empty() {
        match write_exports(
            &|| kernel.render_assembly(asm, out_dir),
            kernel.draws(),
            kernel.drafts(),
            out_dir,
            &board,
        ) {
            Ok(e) => drawn.exports = e,
            Err(f) => failures.push(f),
        }
    }
    if !failures.is_empty() {
        return Err(failures);
    }
    drawn.board = Some(board);
    Ok(drawn)
}

/// Check a design without building anything (Law 5): a part as `check`
/// does; an assembly against the interfaces its parts' own files declare,
/// read relative to `base`, so a mate that does not fit, over-constrains or
/// closes a loop is found before any kernel runs. A part file that cannot be
/// read leaves its interfaces unknown here; its build says why.
pub fn check_design(source: &str, lexicon: &Lexicon, base: &Path) -> Checked {
    check_design_on(KernelProfile::Occt, source, lexicon, base)
}

/// As `check_design`, a part's board predicting on `profile`: the kernel's it
/// is asked for (T5.4a box v). An assembly's own check has no part's counts to
/// predict, and takes none.
pub fn check_design_on(
    profile: KernelProfile,
    source: &str,
    lexicon: &Lexicon,
    base: &Path,
) -> Checked {
    let on = |words| check_on(profile, source, words, &Known::new(), None, &Choose::new());
    let mut first = on(lexicon);
    // the libraries it names, read beside it
    let read = crate::library::with_libraries(&first, base);
    let lexicon = read.as_ref().unwrap_or(lexicon);
    if read.is_some() {
        first = on(lexicon);
    }
    if first.part_files().is_empty() {
        return first;
    }
    let parts = read_parts(&first, lexicon, base, &[]);
    names_taken(&first, &parts.sources).into_iter().fold(
        check_assembly(source, lexicon, &Parts::new(), &parts.offers),
        Checked::with_problem,
    )
}

/// Each part named N whose own file labels a node N at its own top level
/// (REG-E1, cad-core-004; V&S naming rules): the instance's scope is
/// transparent (cad-core-001 ruling 3), so `<instance>.N` would answer to the
/// part and to that node. Refused at the `part` word, with where the part's
/// file labels the other and what it is.
fn names_taken(first: &Checked, sources: &BTreeMap<String, String>) -> Vec<Problem> {
    first
        .part_files()
        .iter()
        .filter_map(|pf| {
            let (at, what) = labels(sources.get(pf.file())?)
                .into_iter()
                .find_map(|(n, at, what)| (n == pf.name()).then_some((at, what)))?;
            Some(Problem {
                kind: ProblemKind::PartNameInItsFile {
                    name: pf.name().to_owned(),
                    file: pf.file().to_owned(),
                    what,
                    at,
                },
                loc: pf.loc(),
            })
        })
        .collect()
}

/// A warning for each end of a travel where what the freedom carries
/// stands with its centre of gravity outside the support polygon (brief
/// §5.9.2; cad-core-027-R4 ruling OQ3: W0005, never a refusal), at the line
/// that names the instance.
fn margin_warnings(assembly: Option<&AssemblyFacts>, source: &str) -> Vec<Problem> {
    let Some(a) = assembly else {
        return Vec::new();
    };
    let named = labels(source);
    a.travel
        .iter()
        .filter_map(|t| {
            let margin = t.support_margin.filter(|m| *m < 0.0)?;
            let loc = named
                .iter()
                .find(|(n, _, what)| *n == t.instance && what == "instance")
                .map_or(
                    Loc {
                        line: 0,
                        col: 0,
                        end_line: 0,
                        end_col: 0,
                    },
                    |(_, l, _)| *l,
                );
            Some(Problem {
                kind: ProblemKind::SupportMargin {
                    instance: t.instance.clone(),
                    at: format!("{} {} of its travel", t.at, t.unit),
                    margin: format!("{:.4}", -margin),
                },
                loc,
            })
        })
        .collect()
}

/// The names a design labels at its own top level, each where it is written
/// and what labels it: `:as <name>` after a word (`pad`, `expose` as an
/// interface, a definition's use), and a sketch's own name. A definition's
/// body and an open sketch's elements are scopes of their own and left out.
fn labels(src: &str) -> Vec<(String, Loc, String)> {
    let read = cad_vocab::api::read::read(src);
    let toks = read.tokens();
    let word = |k: usize| match toks.get(k).map(Token::kind) {
        Some(TokenKind::Word(w)) => Some(w.as_str()),
        Some(_) | None => None,
    };
    let named = |k: usize| matches!(toks.get(k).map(Token::kind), Some(TokenKind::Named(_)));
    let mut out = Vec::new();
    let (mut in_def, mut in_sketch) = (false, false);
    for (i, t) in toks.iter().enumerate() {
        let next = i.saturating_add(1);
        if matches!(t.kind(), TokenKind::DefStart) {
            in_def = true;
        } else if matches!(t.kind(), TokenKind::DefEnd) {
            in_def = false;
        } else if in_def {
            continue;
        } else if word(i) == Some("sketch") {
            in_sketch = true;
            if let (Some(n), Some(at)) = (word(next), toks.get(next)) {
                out.push((n.to_owned(), at.loc(), "sketch".to_owned()));
            }
        } else if word(i) == Some("end-sketch") {
            in_sketch = false;
        } else if !in_sketch
            && matches!(t.kind(), TokenKind::Named(k) if k == "as")
            && let (Some(n), Some(at)) = (word(next), toks.get(next))
        {
            // the word the `:as` belongs to: the last before it that is not
            // a named value's
            let what = (0..i)
                .rev()
                .find(|k| word(*k).is_some() && !k.checked_sub(1).is_some_and(named))
                .and_then(word)
                .map_or("node", |w| if w == "expose" { "interface" } else { w });
            out.push((n.to_owned(), at.loc(), what.to_owned()));
        }
    }
    out
}

/// Whether a checked design is an assembly: it names parts made in files of
/// their own, or places instances.
pub(crate) fn is_assembly(rep: &Checked) -> bool {
    !rep.part_files().is_empty() || !rep.board().iter::<InstanceId>().is_empty()
}

/// The problems that refuse a build: errors, and the explicit gaps refused.
fn check_errors(rep: &Checked) -> Vec<Problem> {
    rep.problems()
        .iter()
        .filter(|p| p.is_error() || is_gap_refusal(p))
        .cloned()
        .collect()
}

/// The part files an assembly names, read: each one's source and what it
/// offers, by the file as written; which of them are sub-assemblies; and the
/// failures.
struct Read {
    sources: BTreeMap<String, String>,
    offers: Offers,
    assemblies: BTreeSet<String>,
    failures: Vec<Failure>,
}

/// Each part's own file, read and checked: its source and the interfaces it
/// declares, by the file as written. A file that names parts of its own is a
/// sub-assembly: what it offers is what it exposes outward from its
/// instances, checked against its own parts' files, read relative to it. A
/// file that cannot be read, whose own parts fail, or that names itself
/// through its parts (`within`, the sub-assemblies being read) is a failure.
fn read_parts(first: &Checked, lexicon: &Lexicon, base: &Path, within: &[PathBuf]) -> Read {
    let mut read = Read {
        sources: BTreeMap::new(),
        offers: Offers::new(),
        assemblies: BTreeSet::new(),
        failures: Vec::new(),
    };
    for pf in first.part_files() {
        if read.sources.contains_key(pf.file()) {
            continue;
        }
        let failure = |why: String, its_own: Vec<Failure>| Failure::Part {
            name: pf.name().to_owned(),
            file: pf.file().to_owned(),
            why,
            failures: its_own,
        };
        let path = base.join(pf.file());
        if let Some(why) = outside_the_project(base, &path) {
            read.failures.push(failure(why, Vec::new()));
            continue;
        }
        let src = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                read.failures.push(failure(
                    format!("cannot read {}: {e}", path.display()),
                    Vec::new(),
                ));
                continue;
            }
        };
        let own_base = path.parent().unwrap_or(base);
        let mut own = check(&src, lexicon);
        let own_lexicon = crate::library::with_libraries(&own, own_base);
        let lexicon = own_lexicon.as_ref().unwrap_or(lexicon);
        if own_lexicon.is_some() {
            own = check(&src, lexicon);
        }
        if is_assembly(&own) {
            let at = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if within.contains(&at) {
                read.failures.push(failure(
                    "it names itself through its parts: a sub-assembly holds what it is made of, not itself"
                        .to_owned(),
                    Vec::new(),
                ));
                continue;
            }
            let mut inside = within.to_vec();
            inside.push(at);
            let theirs = read_parts(&own, lexicon, own_base, &inside);
            if !theirs.failures.is_empty() {
                read.failures.push(failure(
                    "its own parts could not be read".to_owned(),
                    theirs.failures,
                ));
                continue;
            }
            let exposed = check_assembly(&src, lexicon, &Parts::new(), &theirs.offers).offers();
            read.offers.insert(pf.file().to_owned(), exposed);
            read.assemblies.insert(pf.file().to_owned());
        } else {
            read.offers.insert(pf.file().to_owned(), own.offers());
        }
        read.sources.insert(pf.file().to_owned(), src);
    }
    read
}

/// The state of an instance lowered to no object (a `tbd` part with no
/// envelope, cad-asm-001 ruling 2): the kernel has nothing of it to report.
const PENDING: &str = "pending";

/// The common volume, in mm³, above which two placed shapes interfere: the
/// report's four places.
const INTERFERENCE_TOL: f64 = 1e-3;

/// How near the kernel's box for a link is to the board's, in mm: the
/// report's four places.
const BOX_TOL: f64 = 1e-3;

/// How near a link's volume is to its part's, in mm³: the report's four
/// places, and a turned shape's rounding.
fn volume_tol(v: f64) -> f64 {
    1e-3 + v.abs() * 1e-9
}

/// What the kernel reported of the assembly's links, held against what the
/// board predicts: each link's state, its box (exact for a turn by quarters
/// about an axis, else within the box the part's corners reach), its volume
/// (a made part's), how many there are and their total volume. Every
/// difference is a failure, named.
fn read(
    board: &Board,
    asm: &Assembly,
    report: &Report,
) -> Result<(Vec<InstanceFacts>, AssemblyFacts), Vec<Failure>> {
    let mut failures = Vec::new();
    let mut out = Vec::new();
    let differs =
        |name: &str, what: &'static str, predicted: String, reported: String| Failure::Instance {
            name: name.to_owned(),
            what,
            predicted,
            reported,
        };
    let ids = board.iter::<InstanceId>();
    // one link for each instance that lowered to an object
    let count: Option<usize> = report.get("assembly.links").and_then(|n| n.parse().ok());
    if count != Some(asm.links.len()) {
        failures.push(differs(
            "assembly",
            "instances",
            asm.links.len().to_string(),
            format!("{count:?}"),
        ));
    }
    let (mut total, mut predicted_total) = (0.0, 0.0);
    let mut masses: Vec<MassFacts> = Vec::new();
    let mut massless: Vec<String> = Vec::new();
    for id in ids.iter().copied() {
        let (Some(i), Some(p)) = (board.get(id), board.part_of(id).and_then(|p| board.get(p)))
        else {
            continue;
        };
        let Some(link) = asm.links.iter().find(|l| l.instance == i.name()) else {
            // lowered to no object: counted, pending, nothing to read back
            out.push(InstanceFacts {
                name: i.name().to_owned(),
                part: p.name().to_owned(),
                tbd: p.is_tbd(),
                placement: i.placement(),
                state: PENDING.to_owned(),
                bbox: None,
                volume: None,
                mass: None,
            });
            continue;
        };
        let key = |what: &str| format!("link.{}.{what}", link.name);
        let state = report.get(&key("state")).cloned().unwrap_or_default();
        if state != "ok" {
            failures.push(differs(i.name(), "state", "ok".to_owned(), state.clone()));
        }
        let bbox = report.get(&key("bbox")).and_then(|b| bounds(b));
        let volume: Option<f64> = report.get(&key("volume")).and_then(|v| v.parse().ok());
        let prediction = board.predict_instance(id);
        if let Some(predicted) = prediction {
            let agrees = bbox.is_some_and(|b| {
                if predicted.exact() {
                    predicted.bbox().same(b, BOX_TOL)
                } else {
                    predicted.bbox().holds(b, BOX_TOL)
                }
            });
            if !agrees {
                failures.push(differs(
                    i.name(),
                    if predicted.exact() {
                        "bounding box"
                    } else {
                        "bounding box (within)"
                    },
                    format!("{:?}", predicted.bbox()),
                    format!("{bbox:?}"),
                ));
            }
            if let Some(pv) = predicted.volume() {
                // a sub-assembly's link shows its placeholders too: the
                // total is of made parts
                let shown = match p.source() {
                    PartSource::Made { facts: Some(f), .. } => {
                        f.assembly.as_ref().map_or(0.0, |a| a.placeholders)
                    }
                    PartSource::Made { facts: None, .. } | PartSource::Tbd { .. } => 0.0,
                };
                match volume {
                    Some(v) if (v - pv).abs() <= volume_tol(pv) => {
                        total += v - shown;
                        predicted_total += pv - shown;
                    }
                    other => failures.push(differs(
                        i.name(),
                        "volume",
                        pv.to_string(),
                        format!("{other:?}"),
                    )),
                }
            }
        }
        // its part's mass, stood where the instance is (T7.3)
        let mass = match p.source() {
            PartSource::Made { facts: Some(f), .. } => f.mass.map(|m| stood(m, link)),
            PartSource::Made { facts: None, .. } | PartSource::Tbd { .. } => None,
        };
        match mass {
            Some(m) => masses.push(m),
            None if !p.is_tbd() => massless.push(i.name().to_owned()),
            None => {}
        }
        out.push(InstanceFacts {
            name: i.name().to_owned(),
            part: p.name().to_owned(),
            tbd: p.is_tbd(),
            placement: i.placement(),
            state,
            bbox,
            volume,
            mass,
        });
    }
    if failures.is_empty() && (total - predicted_total).abs() > volume_tol(predicted_total) {
        failures.push(differs(
            "assembly",
            "total volume",
            predicted_total.to_string(),
            total.to_string(),
        ));
    }
    // interference, a pair at a time, of the links with a shape: clear by
    // bounds where the lowering held their boxes apart, else the kernel's
    let shaped: Vec<(&cad_document::api::assembly::Link, bool)> = asm
        .links
        .iter()
        .map(|l| (l, matches!(l.target, LinkTarget::Placeholder(_))))
        .collect();
    let mut interference = Vec::new();
    for (i, (x, xe)) in shaped.iter().enumerate() {
        for (j, (y, ye)) in shaped.iter().enumerate().skip(i.saturating_add(1)) {
            let envelope = *xe || *ye;
            if !asm.asked.contains(&(i, j)) {
                interference.push(InterferenceFacts {
                    a: x.instance.clone(),
                    b: y.instance.clone(),
                    volume: None,
                    clear_by_bounds: true,
                    interferes: false,
                    distance: None,
                    touching: false,
                    envelope,
                });
                continue;
            }
            let key = format!("common.{}.{}", x.name, y.name);
            let apart = report
                .get(&format!("distance.{}.{}", x.name, y.name))
                .and_then(|v| v.parse::<f64>().ok());
            match report.get(&key).and_then(|v| v.parse::<f64>().ok()) {
                Some(v) => interference.push(InterferenceFacts {
                    a: x.instance.clone(),
                    b: y.instance.clone(),
                    volume: Some(v),
                    clear_by_bounds: false,
                    interferes: v > INTERFERENCE_TOL,
                    distance: apart,
                    touching: v <= INTERFERENCE_TOL && apart.is_some_and(|d| d <= INTERFERENCE_TOL),
                    envelope,
                }),
                None => failures.push(differs(
                    &x.instance,
                    "interference",
                    format!("a common volume with `{}`", y.instance),
                    "none reported".to_owned(),
                )),
            }
        }
    }
    // a sub-assembly's own pairs, asked through its link where this one
    // stands it (T6.6), named through it as the report names its bodies
    for p in &asm.nested {
        let Some(l) = asm.links.get(p.link) else {
            continue;
        };
        let (x, y) = (p.a_sub.trim_end_matches('.'), p.b_sub.trim_end_matches('.'));
        let (a, b) = (
            format!("{}'s {}", l.instance, p.a),
            format!("{}'s {}", l.instance, p.b),
        );
        let read = |k: &str| {
            report
                .get(&format!("{k}.{}.{x}.{y}", l.name))
                .and_then(|v| v.parse::<f64>().ok())
        };
        match read("common") {
            Some(v) => {
                let apart = read("distance");
                interference.push(InterferenceFacts {
                    a,
                    b,
                    volume: Some(v),
                    clear_by_bounds: false,
                    interferes: v > INTERFERENCE_TOL,
                    distance: apart,
                    touching: v <= INTERFERENCE_TOL && apart.is_some_and(|d| d <= INTERFERENCE_TOL),
                    envelope: false,
                });
            }
            None => failures.push(differs(
                &a,
                "interference",
                format!("a common volume with `{b}`"),
                "none reported".to_owned(),
            )),
        }
    }
    if failures.is_empty() {
        Ok((
            out,
            AssemblyFacts {
                instances: ids.len(),
                volume: total,
                mates: mates(board),
                dof: ledger(board),
                interference,
                bom: board
                    .iter::<BomId>()
                    .first()
                    .and_then(|b| board.get(*b))
                    .map(|b| b.items().to_vec()),
                balloons: Vec::new(),
                tables: Vec::new(),
                travel: Vec::new(),
                frames: Vec::new(),
                mass: summed(&masses),
                massless,
            },
        ))
    } else {
        Err(failures)
    }
}

/// The instance a freedom moves and each instance beyond it in the mate
/// tree (the ones `swept` carries with it), by name.
fn carried_by(board: &Board, instance: InstanceId) -> Vec<String> {
    let mut moving = vec![instance];
    for m in board.mobility() {
        if m.parent().is_some_and(|p| moving.contains(&p)) && !moving.contains(&m.instance()) {
            moving.push(m.instance());
        }
    }
    moving
        .into_iter()
        .filter_map(|i| board.get(i).map(|i| i.name().to_owned()))
        .collect()
}

/// The unit a travel's ends are in, its freedom's: `deg` about a turn, `mm`
/// along a slide (cad-core-029 ruling OQ3).
fn travel_unit(board: &Board, instance: InstanceId) -> &'static str {
    let turns = board
        .mobility()
        .into_iter()
        .find(|m| m.instance() == instance)
        .is_some_and(|m| m.freedoms().iter().any(|f| f.starts_with("about")));
    if turns { "deg" } else { "mm" }
}

/// The support polygon of the freedom's instance (§5.9.2): the hull, seen from
/// above, of the faces its parent is clamped to another by: the parent's
/// face interfaces mated to an instance it is also bolted to (a bolt pattern
/// or circle between the same two), where the mates have put them.
fn support_polygon(board: &Board, instance: InstanceId) -> Vec<[f64; 2]> {
    let Some(parent) = board
        .mobility()
        .into_iter()
        .find(|m| m.instance() == instance)
        .and_then(|m| m.parent())
    else {
        return Vec::new();
    };
    // each mate of the parent: the instance at its other end, and the parent's own interface
    let mut ends: Vec<(InstanceId, InterfaceKind, String)> = Vec::new();
    for id in board.iter::<MateId>() {
        let Some(m) = board.get(id) else { continue };
        let [a, b] = m.ends();
        let (mine, theirs) = if a.instance() == parent {
            (a, b)
        } else if b.instance() == parent {
            (b, a)
        } else {
            continue;
        };
        // what it is clamped to, not what it carries: the freedom's own mates are the articulation
        if theirs.instance() == instance {
            continue;
        }
        ends.push((
            theirs.instance(),
            mine.interface().kind,
            mine.interface().name.clone(),
        ));
    }
    let mut corners: Vec<[f64; 2]> = Vec::new();
    for (other, kind, name) in &ends {
        let clamped = ends.iter().any(|(o, k, _)| {
            o == other && matches!(k, InterfaceKind::BoltPattern | InterfaceKind::BoltCircle)
        });
        if *kind != InterfaceKind::Face || !clamped {
            continue;
        }
        if let Some(InterfaceGeometry::Plane(p)) = board.interface_at(parent, name) {
            for c in &p.outline {
                if let Curve::Line { from, to } = c {
                    corners.push([from[0], from[1]]);
                    corners.push([to[0], to[1]]);
                }
            }
        }
    }
    support::hull(&corners)
}

/// A part's mass and centre stood where its instance is: turned `angle`
/// degrees about `axis` (Rodrigues), then moved to `at`, as the link lowers it.
fn stood(m: MassFacts, link: &cad_document::api::assembly::Link) -> MassFacts {
    let [x, y, z] = m.centre;
    let n = link.axis.iter().map(|c| c * c).sum::<f64>().sqrt();
    let k = if n > 1e-12 {
        link.axis.map(|c| c / n)
    } else {
        [0.0, 0.0, 1.0]
    };
    let (s, c) = link.angle.to_radians().sin_cos();
    let v = [x, y, z];
    let dot: f64 = k.iter().zip(&v).map(|(a, b)| a * b).sum();
    let [kx, ky, kz] = k;
    let cross = [ky * z - kz * y, kz * x - kx * z, kx * y - ky * x];
    let turned = [
        v[0] * c + cross[0] * s + k[0] * dot * (1.0 - c),
        v[1] * c + cross[1] * s + k[1] * dot * (1.0 - c),
        v[2] * c + cross[2] * s + k[2] * dot * (1.0 - c),
    ];
    MassFacts {
        kg: m.kg,
        centre: [
            turned[0] + link.at[0],
            turned[1] + link.at[1],
            turned[2] + link.at[2],
        ],
    }
}

/// Each joint closing a loop that is not met on `board`, the board a travel
/// of `instance` is swept to at `at` (T8.9): verified as at rest (C0070),
/// each a failure naming the mate and its gap.
fn open_loops(board: &Board, instance: &str, at: &str) -> Vec<Failure> {
    board
        .redundant_mates()
        .into_iter()
        // a joint only: an engagement (a dog mate) is verified at rest, and
        // what it engages at the ends is reported (rulings on cad-core-043, 1)
        .filter(|id| board.get(*id).is_some_and(|m| m.dog().is_none()))
        .filter_map(|id| match board.verify(id)? {
            cad_board::api::assembly::Verification::Inconsistent(gap) => Some(Failure::LoopOpen {
                mate: board.get(id).map_or("?", |m| m.name()).to_owned(),
                instance: instance.to_owned(),
                at: at.to_owned(),
                gap,
            }),
            cad_board::api::assembly::Verification::Consistent => None,
        })
        .collect()
}

/// The masses summed, their centre the mass-weighted mean; `None` for none.
fn summed(ms: &[MassFacts]) -> Option<MassFacts> {
    let kg: f64 = ms.iter().map(|m| m.kg).sum();
    if ms.is_empty() || kg <= 0.0 {
        return None;
    }
    let at = |i: usize| -> f64 {
        ms.iter()
            .map(|m| m.kg * m.centre.get(i).copied().unwrap_or(0.0))
            .sum::<f64>()
            / kg
    };
    Some(MassFacts {
        kg,
        centre: [at(0), at(1), at(2)],
    })
}

/// The mates, in the order written, with their fits: `solved` where the
/// solver placed the instance they hold.
pub(crate) fn mates(board: &Board) -> Vec<MateFacts> {
    let solved: Vec<&str> = board
        .mobility()
        .iter()
        .filter(|m| board.get(m.instance()).is_some_and(|i| i.solved()))
        .flat_map(|m| m.mates().to_vec())
        .filter_map(|id| board.get(id).map(|m| m.name()))
        .collect();
    let end = |e: &cad_board::api::assembly::MateEnd| {
        let name = board.get(e.instance()).map_or("?", |i| i.name());
        format!("{name}.{}", e.interface().name)
    };
    let redundant = board.redundant_mates();
    board
        .iter::<MateId>()
        .into_iter()
        .filter_map(|id| board.get(id).map(|m| (id, m)))
        .map(|(id, m)| {
            let [a, b] = m.ends();
            MateFacts {
                name: m.name().to_owned(),
                mating: m.mating().name(),
                ends: [end(a), end(b)],
                state: if board.mate_pending(m) {
                    "pending"
                } else if solved.contains(&m.name()) {
                    "solved"
                } else if redundant.contains(&id) {
                    // closing a loop: verified, never placed by (cad-core-005 ruling 3)
                    match board.verify(id) {
                        Some(cad_board::api::assembly::Verification::Consistent) => "consistent",
                        Some(cad_board::api::assembly::Verification::Inconsistent(_)) => {
                            "inconsistent"
                        }
                        None => "unverified",
                    }
                } else {
                    "mated"
                },
                fit: m.fit().map(|f| match f {
                    Ok(report) => report.describe(),
                    Err(open) => open.clone(),
                }),
            }
        })
        .collect()
}

/// The assembly's DoF ledger, from the board: the counts, the mobility after
/// each mate, and each instance's freedom left.
pub(crate) fn ledger(board: &Board) -> AssemblyDofFacts {
    let dof = board.assembly_dof();
    let (instances, grounded, removed) = dof.counts();
    let name = |i: InstanceId| board.get(i).map_or("?", |i| i.name()).to_owned();
    let mates = board.iter::<MateId>();
    let pending = mates
        .iter()
        .filter_map(|m| board.get(*m))
        .filter(|m| board.mate_pending(m))
        .count();
    AssemblyDofFacts {
        instances,
        grounded,
        removed,
        mobility: dof.mobility(),
        pending: u32::try_from(pending).unwrap_or(u32::MAX),
        after: board
            .mobility_after_each_mate()
            .into_iter()
            .map(|(m, n)| (board.get(m).map_or("?", |m| m.name()).to_owned(), n))
            .collect(),
        each: board
            .mobility()
            .iter()
            .map(|m| InstanceDofFacts {
                name: name(m.instance()),
                dof: m.dof(),
                freedoms: m.freedoms(),
                pending: m.pending(),
            })
            .collect(),
        nested: board.freedom_report(),
        note: NECESSARY_NOT_SUFFICIENT,
    }
}

/// `f` of the two points, axis by axis.
fn each(p: [f64; 3], q: [f64; 3], f: impl Fn(f64, f64) -> f64) -> [f64; 3] {
    let ([px, py, pz], [qx, qy, qz]) = (p, q);
    [f(px, qx), f(py, qy), f(pz, qz)]
}

/// The kernel's facts of an assembly as a whole: valid (every link agreed),
/// the links with a shape, the made parts' total volume, the box all the
/// shapes fill, and the run's version, worker, stderr and substrate.
fn facts_of(instances: &[InstanceFacts], a: &AssemblyFacts, r: &Report) -> KernelFacts {
    let boxes: Vec<BoundingBox> = instances.iter().filter_map(|i| i.bbox).collect();
    let union = boxes.iter().copied().reduce(|p, q| BoundingBox {
        min: each(p.min, q.min, f64::min),
        max: each(p.max, q.max, f64::max),
    });
    KernelFacts {
        valid: true,
        solids: u32::try_from(boxes.len()).unwrap_or(u32::MAX),
        volume: a.volume,
        centre: a.mass.map(|m| m.centre),
        bbox: union.map_or([0.0; 3], |b| each(b.max, b.min, |hi, lo| hi - lo)),
        bounds: union,
        version: r.get("kernel.version").cloned(),
        worker: r.get("kernel.worker").cloned().unwrap_or_default(),
        worker_pid: r.get("kernel.worker_pid").and_then(|p| p.parse().ok()),
        worker_starts: r.get("kernel.worker_starts").and_then(|p| p.parse().ok()),
        stderr: r.get("kernel.stderr").cloned().unwrap_or_default(),
        substrate: substrate_facts(r),
    }
}

/// Why a part file a design names may not be read: it lies outside the
/// design's project (cad-core-000 ruling 2, as the server's tool paths are):
/// the nearest of the design's directory and its ancestors holding `.git`,
/// else `Cargo.toml`, else the directory itself. `None` for a file inside it,
/// or one not there to read (that refusal is the read's).
pub(crate) fn outside_the_project(base: &Path, part: &Path) -> Option<String> {
    let base = std::fs::canonicalize(base).ok()?;
    let at = std::fs::canonicalize(part).ok()?;
    let root = [".git", "Cargo.toml"]
        .iter()
        .find_map(|marker| base.ancestors().find(|d| d.join(marker).exists()))
        .unwrap_or(&base)
        .to_path_buf();
    (!at.starts_with(&root)).then(|| {
        format!(
            "{} is outside the project ({}): a design reads parts only inside it",
            part.display(),
            root.display()
        )
    })
}

/// How near an assembly's STEP volume is to its instances' reported ones, in mm³
/// (the report gives four places over each instance, summed).
const STEP_VOLUME_TOL: f64 = 1e-2;

/// The assembly's document as a STEP, read by cad-inspect, the kernel-neutral
/// reader: a solid at least for each instance (a sub-assembly stands as its
/// parts), and their volumes summing to the volumes the kernel reported of the
/// instances. A volume cad-inspect cannot compute (a bulging face) is not compared.
fn step_holds_assembly(file: &Path, instances: &[Option<f64>]) -> Result<(), String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let solids = cad_inspect::api::inspect_solids(&text).map_err(|e| e.to_string())?;
    if solids.len() < instances.len() {
        return Err(format!(
            "the STEP holds {} solids, the assembly {} instances",
            solids.len(),
            instances.len()
        ));
    }
    let theirs: Option<Vec<f64>> = solids.iter().map(|(_, i)| i.volume).collect();
    let ours: Option<Vec<f64>> = instances.iter().copied().collect();
    if let (Some(theirs), Some(ours)) = (theirs, ours) {
        let (step, kernel): (f64, f64) = (theirs.iter().sum(), ours.iter().sum());
        if (step - kernel).abs() > STEP_VOLUME_TOL {
            return Err(format!(
                "volume: the kernel's {kernel:.4}, the STEP's {step:.4}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod step_tests {
    use super::step_holds_assembly;
    use std::path::Path;

    /// A Fusion STEP of one solid, 44800.6194 mm³ (cad-inspect's fixture).
    fn pad() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../cad-inspect/tests/fixtures/fusion-key-pad.step")
    }

    #[test]
    fn a_step_of_the_instances_volume_holds() {
        assert!(step_holds_assembly(&pad(), &[Some(44800.6194)]).is_ok());
    }

    #[test]
    fn a_step_of_another_volume_is_a_contradiction() {
        let why = step_holds_assembly(&pad(), &[Some(44000.0)]).unwrap_err();
        assert!(why.starts_with("volume:"), "{why}");
    }

    #[test]
    fn a_step_with_fewer_solids_than_instances_is_a_contradiction() {
        let why = step_holds_assembly(&pad(), &[Some(1.0), Some(2.0)]).unwrap_err();
        assert!(why.contains("1 solids, the assembly 2 instances"), "{why}");
    }

    #[test]
    fn a_volume_the_kernel_did_not_report_is_not_compared() {
        assert!(step_holds_assembly(&pad(), &[None]).is_ok());
    }
}
