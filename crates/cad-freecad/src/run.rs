use crate::emit::{assembly_to_python, body_script, primer, render_to_python};
use cad_lower::api::{
    assembly::Assembly,
    drawing::{Drawing, ExportKind},
    part::Body,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Default location of the headless FreeCAD binary on macOS. Override with `FREECADCMD`.
pub(crate) const FREECADCMD: &str = "/Applications/FreeCAD.app/Contents/Resources/bin/freecadcmd";

/// Default location of the FreeCAD GUI binary on macOS: the renderer for a
/// page as SVG or PDF. `FREECAD_GUI` naming a file overrides it.
pub(crate) const FREECAD_GUI: &str = "/Applications/FreeCAD.app/Contents/MacOS/FreeCAD";

/// How long the GUI renderer pauses before it settles a page the second
/// time, when the first left something undrawn.
pub(crate) const RETRY_PAUSE_MS: u32 = 5000;

/// How long the GUI renderer may take before it is stopped.
const RENDER_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(180);

/// The headless binary: `FREECADCMD` if set, else the default.
pub(crate) fn freecadcmd() -> String {
    std::env::var("FREECADCMD").unwrap_or_else(|_| FREECADCMD.to_string())
}

/// The headless binary as a run starts it: with its user settings in a
/// file of the engine's own (`-u`), so that what an emitted script sets (the
/// backup preference off, cad-asm-004 ruling 5) is never saved into the
/// user's own FreeCAD settings when the process ends (probed on 1.1.4: a
/// per-run `freecadcmd` saves them), and a run does not read them either.
/// The settings are pinned in the repository beside the schemas
/// (`substrate/headless-user.cfg`, cad-asm-005 ruling 4), so a run on
/// another machine reads the same preferences; each process starts from a
/// fresh copy of them in the cache (the process saves into its copy when it
/// ends), written whole and renamed into place so no start reads half of it.
/// The system settings are pinned beside them (`-s`, cad-asm-006 ruling 2):
/// FreeCAD rewrites its `system.cfg` on every run, so no run writes outside
/// the cache.
pub(crate) fn headless() -> Result<Command, std::io::Error> {
    let mut c = Command::new(freecadcmd());
    pinned_settings(&mut c)?;
    Ok(c)
}

/// Start `c` on fresh copies of the pinned settings, user (`-u`) and system
/// (`-s`): the GUI renderer's start too (cad-asm-006 ruling 3).
fn pinned_settings(c: &mut Command) -> Result<(), std::io::Error> {
    c.arg("-u").arg(pinned_copy(SETTINGS)?);
    c.arg("-s").arg(pinned_copy(SYSTEM_SETTINGS)?);
    Ok(())
}

/// A fresh copy in the cache of the settings file `name` pinned under
/// `substrate/`.
fn pinned_copy(name: &str) -> Result<PathBuf, std::io::Error> {
    // compiled in, or `CAD_SUBSTRATE_DIR`'s in development
    let (_, pinned) = crate::substrate::pinned(name).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("no pinned {name} (compiled in, or under CAD_SUBSTRATE_DIR)"),
        )
    })?;
    let dir = crate::substrate::cache_dir();
    std::fs::create_dir_all(&dir)?;
    let copy = dir.join(name);
    // a name of the start's own, so that two starting at once do not share it
    static STARTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = STARTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let part = dir.join(format!("{name}.{}.{n}", std::process::id()));
    std::fs::write(&part, pinned)?;
    std::fs::rename(&part, &copy)?;
    Ok(copy)
}

/// The headless settings file's name, pinned under `substrate/` and copied
/// into the cache.
pub(crate) const SETTINGS: &str = "headless-user.cfg";

/// The system settings file's name, pinned and copied beside it.
pub(crate) const SYSTEM_SETTINGS: &str = "headless-system.cfg";

/// FreeCAD's own TechDraw templates, beside the binary that runs them
/// (`Resources/bin/freecadcmd` → `Resources/share/Mod/TechDraw/Templates`):
/// a path only this crate knows (Law 13).
pub(crate) fn templates() -> PathBuf {
    let bin = PathBuf::from(freecadcmd());
    let resources = bin
        .parent()
        .and_then(Path::parent)
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    resources.join("share/Mod/TechDraw/Templates")
}

/// Facts reported back by FreeCAD, keyed as emitted (`body.volume`, ...).
pub type Report = BTreeMap<String, String>;

/// The report's key for what the round's process wrote to stderr.
pub(crate) const STDERR: &str = "kernel.stderr";

#[derive(Debug)]
pub enum RunError {
    Io(std::io::Error),
    Launch(std::io::Error),
    /// FreeCAD ran but never wrote `RESULT done=True` to its facts; carries
    /// what it printed and the facts it wrote.
    Incomplete(String),
    /// The GUI wrote a page before it had drawn all of it, twice: each view
    /// with no geometry and each dimension with no value, named.
    Unsettled(Vec<String>),
    /// The installed FreeCAD's schema is not the pinned one for a type the
    /// document touches (or the version has none pinned): each difference.
    SubstrateDrift(Vec<String>),
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::Io(e) => write!(f, "io: {e}"),
            RunError::Launch(e) => write!(f, "launch freecadcmd: {e}"),
            RunError::Incomplete(out) => write!(f, "FreeCAD run did not complete:\n{out}"),
            RunError::SubstrateDrift(drift) => write!(
                f,
                "the installed FreeCAD is not the pinned substrate: {}",
                drift.join("; ")
            ),
            RunError::Unsettled(missing) => write!(
                f,
                "the GUI wrote the page before it was drawn, after a longer settle too: {}",
                missing.join(", ")
            ),
        }
    }
}

impl std::error::Error for RunError {}

/// Emit the body, run it headless in FreeCAD, and return what FreeCAD saw.
///
/// Writes `<name>.py`, `<name>.FCStd` and `<name>.step` into `out_dir`.
pub fn run(body: &Body, out_dir: &Path) -> Result<Report, RunError> {
    run_in(body, out_dir, None)
}

/// As [`run`], in a session's worker where there is one (the round's report
/// says how it was run: `kernel.worker`).
pub(crate) fn run_in(
    body: &Body,
    out_dir: &Path,
    session: Option<&crate::worker::Session>,
) -> Result<Report, RunError> {
    std::fs::create_dir_all(out_dir).map_err(RunError::Io)?;
    let abs = std::fs::canonicalize(out_dir).map_err(RunError::Io)?;
    let fcstd = abs.join(format!("{}.FCStd", body.name));
    let step = abs.join(format!("{}.step", body.name));
    let script = abs.join(format!("{}.py", body.name));

    // a page is drawn on the template FreeCAD ships for its size, or not at all
    for p in &body.drawing.pages {
        let template = templates().join(crate::emit::template_file(p.size));
        if !template.is_file() {
            return Err(RunError::Incomplete(format!(
                "no template for page `{}` at {}",
                p.name,
                template.display()
            )));
        }
    }
    // a page this run writes out is not taken from an earlier run
    for e in body
        .drawing
        .exports
        .iter()
        .filter(|e| e.kind == ExportKind::Dxf)
    {
        let _ = std::fs::remove_file(abs.join(&e.path));
    }
    let py = body_script(
        body,
        &fcstd.to_string_lossy(),
        &step.to_string_lossy(),
        &facts_of(&script),
    );
    execute(py, &script, session)
}

/// Emit the assembly, run it headless in FreeCAD, and return what FreeCAD
/// saw of it (T3.1 step 3). Writes `<name>.py` and `<name>.FCStd` into
/// `out_dir`, and each placeholder's document; the parts' documents are their
/// own builds'.
pub fn run_assembly(a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
    run_assembly_in(a, out_dir, None)
}

/// As [`run_assembly`], in a session's worker where there is one.
pub(crate) fn run_assembly_in(
    a: &Assembly,
    out_dir: &Path,
    session: Option<&crate::worker::Session>,
) -> Result<Report, RunError> {
    std::fs::create_dir_all(out_dir).map_err(RunError::Io)?;
    let abs = std::fs::canonicalize(out_dir).map_err(RunError::Io)?;
    let fcstd = abs.join(format!("{}.FCStd", a.name));
    let script = abs.join(format!("{}.py", a.name));
    let py = assembly_to_python(a, &abs, &fcstd.to_string_lossy(), &facts_of(&script));
    execute(py, &script, session)
}

/// Check the substrate a script stands on, write it and run it, and head its
/// report with the substrate.
fn execute(
    py: String,
    script: &Path,
    session: Option<&crate::worker::Session>,
) -> Result<Report, RunError> {
    // the substrate it stands on: refused where it is not the pinned one for a
    // type the document touches; `CAD_SUBSTRATE_DRIFT=report` (the conformance
    // runner's) runs on and reports the drift instead
    let (substrate, drift) = crate::substrate::check(&crate::substrate::touched(&py))?;
    let report_only = std::env::var("CAD_SUBSTRATE_DRIFT").is_ok_and(|v| v == "report");
    if !drift.set.is_empty() && !report_only {
        return Err(RunError::SubstrateDrift(drift.set));
    }
    std::fs::write(script, py).map_err(RunError::Io)?;
    let mut report = match session {
        Some(s) => s.execute(script)?,
        None => run_headless(script)?,
    };
    let header = [
        ("substrate.kernel", substrate.freecad),
        ("substrate.revision", substrate.revision),
        ("substrate.occt", substrate.occt),
        ("substrate.set_hash", substrate.set_hash),
        ("substrate.schema", substrate.schema),
        (
            "substrate.pinned",
            substrate
                .pinned
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
        ),
        ("substrate.drift", drift.set.join("; ")),
        ("substrate.chain_drift", drift.chain.join("; ")),
    ];
    for (k, v) in header {
        report.insert(k.to_owned(), v);
    }
    Ok(report)
}

/// Where a headless script writes its facts: a file of their own beside it
/// (`<name>.facts`), as the GUI renderer's `render.txt` is, never the
/// kernel's stdout, which carries the kernel's own noise (OCC's progress
/// meter, the STEP writer's banners) and could put it inside a fact line
/// (ruling 1 on cad-core-025-R4). The script and its document share a stem,
/// so either names the file.
pub(crate) fn facts_of(script: &Path) -> PathBuf {
    script.with_extension("facts")
}

/// The facts file of `script`, as the run left it (none read as empty), and
/// gone before the next run so no round reads another's.
pub(crate) fn take_facts(script: &Path) -> String {
    let file = facts_of(script);
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let _ = std::fs::remove_file(&file);
    text
}

/// Run a script in headless FreeCAD and read back the facts it wrote.
pub(crate) fn run_headless(script: &Path) -> Result<Report, RunError> {
    let _ = std::fs::remove_file(facts_of(script));
    let out = headless()
        .map_err(RunError::Io)?
        .arg("-c")
        .arg(format!("exec(open({:?}).read())", script.to_string_lossy()))
        .output()
        .map_err(RunError::Launch)?;
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    let output = String::from_utf8_lossy(&out.stdout).to_string() + &stderr;
    let mut report = done(&take_facts(script), output)?;
    report.insert(STDERR.to_owned(), stderr);
    Ok(report)
}

/// The facts a run wrote, if it says it is done; else the run is Incomplete
/// with what it printed (a traceback, the kernel's messages) and any facts.
/// The file holds facts only, so a fact is a line that starts `RESULT `.
pub(crate) fn done(facts: &str, output: String) -> Result<Report, RunError> {
    let report: Report = facts
        .lines()
        .filter_map(|l| l.strip_prefix("RESULT "))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    if report.get("done").map(String::as_str) != Some("True") {
        return Err(RunError::Incomplete(output + facts));
    }
    Ok(report)
}

/// The GUI binary: `FREECAD_GUI` if it names a file, else the default.
fn freecad_gui() -> PathBuf {
    std::env::var_os("FREECAD_GUI")
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from(FREECAD_GUI))
}

/// The second executor mode: the FreeCAD GUI binary, run on a script that
/// opens the document `run` saved in `out_dir` and writes the pages the body
/// exports as SVG or PDF, which only the GUI's renderer draws (V&S Appendix A).
/// Selected only by `export svg|pdf`; the report says `render.mode=gui`.
/// Writes `<name>.render.py` and reads back `<name>.render.txt`.
pub fn render(body: &Body, out_dir: &Path) -> Result<Report, RunError> {
    render_drawing(&body.drawing, &body.name, out_dir)
}

/// As [`render`], for an assembly's drawing (T3.4): the GUI opens the
/// assembly's document `run_assembly` saved, its links' documents with it,
/// and writes its pages as SVG or PDF.
pub fn render_assembly(a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
    render_drawing(&a.drawing, &a.name, out_dir)
}

/// The GUI's run over the document `<name>.FCStd` in `out_dir`: the pages
/// `drawing` writes as SVG or PDF.
fn render_drawing(drawing: &Drawing, name: &str, out_dir: &Path) -> Result<Report, RunError> {
    let abs = std::fs::canonicalize(out_dir).map_err(RunError::Io)?;
    let fcstd = abs.join(format!("{name}.FCStd"));
    let script = abs.join(format!("{name}.render.py"));
    let result = abs.join(format!("{name}.render.txt"));
    let drawn = drawing.exports.iter().filter(|e| e.kind != ExportKind::Dxf);
    let written: Vec<PathBuf> = drawn.clone().map(|e| abs.join(&e.path)).collect();
    let primers: Vec<PathBuf> = drawn.map(|e| abs.join(primer(&e.path))).collect();
    let forget = || {
        for f in &written {
            let _ = std::fs::remove_file(f);
        }
    };
    let attempt = |retry: bool| {
        forget();
        let py = render_to_python(
            drawing,
            &fcstd.to_string_lossy(),
            &result.to_string_lossy(),
            &abs,
            if retry { RETRY_PAUSE_MS } else { 0 },
            retry,
        );
        std::fs::write(&script, py).map_err(RunError::Io)?;
        let r = run_gui(&script, &result);
        for f in &primers {
            let _ = std::fs::remove_file(f);
        }
        r
    };
    settled(attempt, forget)
}

/// A GUI run that writes a page, judged: a page written before it was drawn
/// is refused and drawn once more (`attempt(true)`: a longer settle, and the
/// page written once to a primer before the write that is kept); then it
/// fails, what was undrawn named (ruling 6 on cad-ref-006). A retry is
/// reported as `render.retried`.
pub(crate) fn settled(
    attempt: impl Fn(bool) -> Result<Report, RunError>,
    forget: impl Fn(),
) -> Result<Report, RunError> {
    let first = attempt(false)?;
    if unsettled(&first).is_empty() {
        return Ok(first);
    }
    let mut second = attempt(true)?;
    let missing = unsettled(&second);
    if !missing.is_empty() {
        forget();
        return Err(RunError::Unsettled(missing));
    }
    second.insert("render.retried".to_owned(), "True".to_owned());
    Ok(second)
}

/// What a GUI run reports it had not drawn when it wrote the page: each view
/// with no visible edge, each dimension with no value, each page whose
/// balloons were not all drawn with their bubbles filled, by the file it was
/// written to (`filled/balloons`, read after it is written; cad-asm-006
/// ruling 3).
pub(crate) fn unsettled(report: &Report) -> Vec<String> {
    report
        .iter()
        .filter_map(|(k, v)| {
            if let Some(view) = k.strip_prefix("settled.view.") {
                let drawn = v.parse::<usize>().is_ok_and(|n| n > 0);
                (!drawn).then(|| format!("view `{view}` has no geometry"))
            } else if let Some(dim) = k.strip_prefix("settled.dim.") {
                let valued = v.parse::<f64>().is_ok_and(|x| x.abs() > 1e-9);
                (!valued).then(|| format!("dimension `{dim}` has no value"))
            } else if let Some(file) = k.strip_prefix("settled.bubbles.") {
                let (filled, all) = v.split_once('/').unwrap_or((v, ""));
                (filled != all)
                    .then(|| format!("`{file}` has {filled} of {all} balloon bubbles drawn filled"))
            } else {
                None
            }
        })
        .collect()
}

/// Run a script in the GUI binary, which writes its facts to `result`; it
/// is stopped if it does not finish in time.
pub(crate) fn run_gui(script: &Path, result: &Path) -> Result<Report, RunError> {
    let _ = std::fs::remove_file(result);
    let mut gui = Command::new(freecad_gui());
    pinned_settings(&mut gui).map_err(RunError::Io)?;
    let mut child = gui
        .arg(script)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(RunError::Launch)?;
    let started = std::time::Instant::now();
    loop {
        if child.try_wait().map_err(RunError::Io)?.is_some() {
            break;
        }
        if started.elapsed() > RENDER_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            return Err(RunError::Incomplete(
                "the GUI renderer did not finish in time".to_owned(),
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    done(
        &std::fs::read_to_string(result).unwrap_or_default(),
        String::new(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ruling 1 on cad-core-025-R4: the facts leave stdout. The kernel writes
    /// its progress meter to stdout with no line end, flushed whenever its
    /// buffer is, so it can land before a fact and inside one; the facts are
    /// read from their own file, and what stdout carries, a fact's mangled
    /// copy with it, is never read as one.
    #[test]
    fn a_fact_is_read_from_its_file_whatever_the_kernel_flushes_around_it() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/run-tests");
        std::fs::create_dir_all(&dir).expect("dir");
        let script = dir.join("progress.py");
        let facts = script.with_extension("facts");
        std::fs::write(
            &script,
            format!(
                "import os\n\
                 open({:?}, 'w').write('RESULT own.v.bed-1.centre=600.0,100.0,105.0\\nRESULT done=True\\n')\n\
                 os.write(1, b'\\t\\t(73 %)\\t\\t(76 %RESULT own.v.bed-1.centre=600.0,')\n\
                 os.write(1, b'(79 %)')\n\
                 os.write(1, b'100.0,105.0\\nRESULT done=True\\n')\n",
                facts.to_string_lossy()
            ),
        )
        .expect("write");
        let r = run_headless(&script).expect("done");
        assert_eq!(
            r.get("own.v.bed-1.centre").map(String::as_str),
            Some("600.0,100.0,105.0")
        );
        assert!(!facts.exists(), "a run's facts file is read once and gone");
    }

    /// A per-run round's stderr is in its report, and in a failing round's
    /// Incomplete (cad-asm-000 ruling 6: the worker's is the same).
    #[test]
    fn a_per_run_rounds_stderr_goes_with_its_report() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/run-tests");
        std::fs::create_dir_all(&dir).expect("dir");
        let ok = dir.join("noisy.py");
        std::fs::write(
            &ok,
            format!(
                "import os\nos.write(2, b'the kernel says: noted\\n')\nopen({:?}, 'w').write('RESULT done=True\\n')\n",
                facts_of(&ok).to_string_lossy()
            ),
        )
        .expect("write");
        let r = run_headless(&ok).expect("a noisy round");
        assert!(
            r.get(STDERR)
                .is_some_and(|e| e.contains("the kernel says: noted"))
        );
        let bad = dir.join("failing.py");
        std::fs::write(
            &bad,
            "import os\nos.write(2, b'the kernel says: no solid\\n')\nraise SystemExit(3)\n",
        )
        .expect("write");
        match run_headless(&bad) {
            Err(RunError::Incomplete(t)) => assert!(t.contains("the kernel says: no solid"), "{t}"),
            other => panic!("a failing round is Incomplete: {other:?}"),
        }
    }

    #[test]
    fn a_page_is_unsettled_by_a_view_without_geometry_or_a_dimension_without_a_value() {
        let report = |pairs: &[(&str, &str)]| -> Report {
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect()
        };
        let drawn = report(&[
            ("settled.view.section_a", "12"),
            ("settled.dim.bore_diameter", "40.0"),
            ("body.volume", "0"),
        ]);
        assert!(unsettled(&drawn).is_empty());
        let not = report(&[
            ("settled.view.section_a", "0"),
            ("settled.view.views_top", "30"),
            ("settled.dim.bore_diameter", "0.0"),
            ("settled.dim.bolts_by", "50.0"),
        ]);
        assert_eq!(
            unsettled(&not),
            [
                "dimension `bore_diameter` has no value",
                "view `section_a` has no geometry"
            ]
        );
    }

    /// A balloon whose bubble the GUI drew transparent (seen under load on
    /// the headstock, cad-asm-006) leaves the page unsettled, refused and
    /// drawn again like a view with no geometry.
    #[test]
    fn a_page_is_unsettled_by_a_balloon_drawn_without_its_fill() {
        let report = |v: &str| -> Report {
            [("settled.bubbles.headstock.svg".to_owned(), v.to_owned())].into()
        };
        assert!(unsettled(&report("4/4")).is_empty());
        assert!(unsettled(&report("0/0")).is_empty());
        assert_eq!(
            unsettled(&report("3/4")),
            ["`headstock.svg` has 3 of 4 balloon bubbles drawn filled"]
        );
        let attempts = std::cell::Cell::new(0);
        let r = settled(
            |retry| {
                attempts.set(attempts.get() + 1);
                Ok(report(if retry { "4/4" } else { "3/4" }))
            },
            || {},
        )
        .expect("settled the second time");
        assert_eq!(
            (attempts.get(), r.get("render.retried")),
            (2, Some(&"True".to_owned()))
        );
    }
}
