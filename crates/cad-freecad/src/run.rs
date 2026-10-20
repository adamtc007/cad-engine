use crate::emit::body_to_python;
use cad_lower::api::Body;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Default location of the headless FreeCAD binary on macOS. Override with `FREECADCMD`.
pub(crate) const FREECADCMD: &str = "/Applications/FreeCAD.app/Contents/Resources/bin/freecadcmd";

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

    let py = body_to_python(body, &fcstd.to_string_lossy(), &step.to_string_lossy());
    std::fs::write(&script, py).map_err(RunError::Io)?;

    let out = Command::new(freecadcmd())
        .arg("-c")
        .arg(format!("exec(open({:?}).read())", script.to_string_lossy()))
        .output()
        .map_err(RunError::Launch)?;
    let text =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);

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
