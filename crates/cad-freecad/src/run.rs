use crate::emit::{body_to_python, render_to_python};
use cad_lower::api::{Body, ExportKind};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Default location of the headless FreeCAD binary on macOS. Override with `FREECADCMD`.
pub(crate) const FREECADCMD: &str = "/Applications/FreeCAD.app/Contents/Resources/bin/freecadcmd";

/// Default location of the FreeCAD GUI binary on macOS: the renderer for a
/// page as SVG or PDF. `FREECAD_GUI` naming a file overrides it.
pub(crate) const FREECAD_GUI: &str = "/Applications/FreeCAD.app/Contents/MacOS/FreeCAD";

/// How long the GUI renderer may take before it is stopped.
const RENDER_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(180);

/// The headless binary: `FREECADCMD` if set, else the default.
pub(crate) fn freecadcmd() -> String {
    std::env::var("FREECADCMD").unwrap_or_else(|_| FREECADCMD.to_string())
}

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

#[derive(Debug)]
pub enum RunError {
    Io(std::io::Error),
    Launch(std::io::Error),
    /// FreeCAD ran but never printed `RESULT done=True`; carries its full output.
    Incomplete(String),
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::Io(e) => write!(f, "io: {e}"),
            RunError::Launch(e) => write!(f, "launch freecadcmd: {e}"),
            RunError::Incomplete(out) => write!(f, "FreeCAD run did not complete:\n{out}"),
        }
    }
}

impl std::error::Error for RunError {}

/// Emit the body, run it headless in FreeCAD, and return what FreeCAD saw.
///
/// Writes `<name>.py`, `<name>.FCStd` and `<name>.step` into `out_dir`.
pub fn run(body: &Body, out_dir: &Path) -> Result<Report, RunError> {
    std::fs::create_dir_all(out_dir).map_err(RunError::Io)?;
    let abs = std::fs::canonicalize(out_dir).map_err(RunError::Io)?;
    let fcstd = abs.join(format!("{}.FCStd", body.name));
    let step = abs.join(format!("{}.step", body.name));
    let script = abs.join(format!("{}.py", body.name));

    // a page this run writes out is not taken from an earlier run
    for e in body
        .drawing
        .exports
        .iter()
        .filter(|e| e.kind == ExportKind::Dxf)
    {
        let _ = std::fs::remove_file(abs.join(&e.path));
    }
    let py = body_to_python(body, &fcstd.to_string_lossy(), &step.to_string_lossy());
    std::fs::write(&script, py).map_err(RunError::Io)?;

    run_headless(&script)
}

/// Run a script in headless FreeCAD and read back the facts it printed.
pub(crate) fn run_headless(script: &Path) -> Result<Report, RunError> {
    let out = Command::new(freecadcmd())
        .arg("-c")
        .arg(format!("exec(open({:?}).read())", script.to_string_lossy()))
        .output()
        .map_err(RunError::Launch)?;
    let text =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    done(text)
}

/// The facts a run reported, if it says it is done.
fn done(text: String) -> Result<Report, RunError> {
    let report: Report = text
        .lines()
        .filter_map(|l| l.strip_prefix("RESULT "))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    if report.get("done").map(String::as_str) != Some("True") {
        return Err(RunError::Incomplete(text));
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
    let abs = std::fs::canonicalize(out_dir).map_err(RunError::Io)?;
    let fcstd = abs.join(format!("{}.FCStd", body.name));
    let script = abs.join(format!("{}.render.py", body.name));
    let result = abs.join(format!("{}.render.txt", body.name));
    let _ = std::fs::remove_file(&result);
    for e in body
        .drawing
        .exports
        .iter()
        .filter(|e| e.kind != ExportKind::Dxf)
    {
        let _ = std::fs::remove_file(abs.join(&e.path));
    }
    let py = render_to_python(
        body,
        &fcstd.to_string_lossy(),
        &result.to_string_lossy(),
        &abs,
    );
    std::fs::write(&script, py).map_err(RunError::Io)?;
    run_gui(&script, &result)
}

/// Run a script in the GUI binary, which writes its facts to `result`; it
/// is stopped if it does not finish in time.
pub(crate) fn run_gui(script: &Path, result: &Path) -> Result<Report, RunError> {
    let _ = std::fs::remove_file(result);
    let mut child = Command::new(freecad_gui())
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
    done(std::fs::read_to_string(result).unwrap_or_default())
}
