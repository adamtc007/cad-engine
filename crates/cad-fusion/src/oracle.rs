//! The Fusion oracle (T5.4): the board's `Oracle` over the transport. Each
//! realise is one run of the emitted script, and a fact for each feature the
//! board holds, read from the B-rep counts the script reports for it, the
//! timeline rolled back to it (T5 rulings on cad-core-011, OQ2).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use cad_board::api::{
    board::{Board, Cad, Facts, NodeKind},
    core::{Cursor, Hash, Key, Oracle, Order, Realised, Schema, Validity},
    ledger::Euler,
};

use cad_board::api::ledger::KernelProfile;
use cad_document::api::assembly::Assembly;
use cad_document::api::kernel::{Kernel, Report, RunError, counts};
use cad_document::api::part::Body;

use crate::emit::{Unemittable, assembly_script, body_script};
use crate::reply::Reply;
use crate::worker::{FusionError, Worker};

/// How long a build may take.
const BUILD_TIMEOUT: Duration = Duration::from_secs(300);

/// What a round builds: the lowered body and, feature by feature, the label
/// the board knows it by.
pub struct Plan {
    body: Body,
    labels: Vec<String>,
}

impl Plan {
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn new(body: Body, labels: Vec<String>) -> Plan {
        Plan { body, labels }
    }
}

/// Why a round did not reach Fusion, or got nothing back.
#[derive(Debug)]
pub enum RealiseError {
    /// The emitter has not written something the body holds.
    Unemittable(Unemittable),
    /// The transport's.
    Fusion(FusionError),
}

impl std::fmt::Display for RealiseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RealiseError::Unemittable(e) => write!(f, "{e}"),
            RealiseError::Fusion(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for RealiseError {}

/// Fusion as the board's oracle: each realise one run of the emitted script
/// through `worker`, its STEP written into `out_dir`; the reply kept.
pub struct Fusion {
    worker: Worker,
    out_dir: PathBuf,
    reply: Option<Reply>,
}

impl Fusion {
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn new(worker: Worker, out_dir: &Path) -> Fusion {
        Fusion {
            worker,
            out_dir: out_dir.to_path_buf(),
            reply: None,
        }
    }

    /// The reply the last realise read its facts from.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn reply(&self) -> Option<&Reply> {
        self.reply.as_ref()
    }
}

/// A step's counts as the script reported them, under the contract's keys,
/// where they balance into a genus.
fn reported(r: &Report, name: &str) -> Option<Facts> {
    let c = counts(r, name)?;
    Some(Facts {
        solids: c.solids,
        euler: Euler {
            vertices: c.vertices,
            edges: c.edges,
            faces: c.faces,
            loops: c.wires,
            shells: c.shells,
            genus: c.genus()?,
        },
    })
}

/// Fusion as the build's kernel: each run one send of the emitted script,
/// its report the add-in's `RESULT` lines. It keeps no runs and draws nothing
/// (W0007). What the emitter has not written, or a script that did not run to
/// its end, is no report, with the reason.
pub struct FusionKernel {
    worker: RefCell<Worker>,
    /// The bodies of the parts this kernel has built, for the assemblies it
    /// makes after (T5.5 R2): a part's script sent once per run, its bodies
    /// read back wherever the same part stands again. Removed with the kernel.
    parts: PathBuf,
    /// The parts run so far: by the hash of the script with its directory left
    /// out, where it was run and what it reported.
    run: RefCell<BTreeMap<Hash, (PathBuf, Report)>>,
    /// The assembly whose script is a directory's `sent.py`: the first one run
    /// there. A travel's two ends are built in the same directory afterwards, and
    /// must not stand in for the assembly when a parent reads its script back.
    sent: RefCell<BTreeMap<PathBuf, String>>,
}

impl FusionKernel {
    pub fn new(worker: Worker) -> FusionKernel {
        static N: AtomicU64 = AtomicU64::new(0);
        FusionKernel {
            worker: RefCell::new(worker),
            parts: std::env::temp_dir().join(format!(
                "cad-fusion-parts-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            )),
            run: RefCell::new(BTreeMap::new()),
            sent: RefCell::new(BTreeMap::new()),
        }
    }
}

impl Drop for FusionKernel {
    fn drop(&mut self) {
        // a directory not removed is only a temporary one left
        std::fs::remove_dir_all(&self.parts).ok();
    }
}

/// Every file under `from`, copied to `to`.
fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let target = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_dir(&e.path(), &target)?;
        } else {
            std::fs::copy(e.path(), target)?;
        }
    }
    Ok(())
}

impl Kernel for FusionKernel {
    fn profile(&self) -> KernelProfile {
        KernelProfile::Unseamed
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        std::fs::create_dir_all(out_dir).map_err(RunError::Io)?;
        // the add-in writes the STEP from its own working directory
        let out = out_dir.canonicalize().map_err(RunError::Io)?;
        let script = body_script(body, &out).map_err(|e| RunError::Incomplete(e.to_string()))?;
        // beside the STEP it writes: what was sent is what a failure's line names
        std::fs::write(out.join("sent.py"), &script).map_err(RunError::Io)?;
        // the same part run before, in another directory (another variant's): its
        // files and its report, not another send
        let key = Hash::of(
            script
                .replace(&out.to_string_lossy().into_owned(), "")
                .as_bytes(),
        );
        let before = self.run.borrow().get(&key).cloned();
        if let Some((there, report)) = before
            && there != out
            && there.join("sent.py").is_file()
            && copy_dir(&there, &out).is_ok()
        {
            std::fs::write(out.join("sent.py"), &script).map_err(RunError::Io)?;
            return Ok(report);
        }
        let reply = self
            .worker
            .borrow_mut()
            .send(&script, BUILD_TIMEOUT)
            .map_err(|e| RunError::Incomplete(e.to_string()))?;
        if !reply.ok() {
            return Err(RunError::Incomplete(format!(
                "{:?}\n{}",
                reply.error(),
                reply.stderr()
            )));
        }
        let report = reply.results();
        self.run.borrow_mut().insert(key, (out, report.clone()));
        Ok(report)
    }

    /// The assembly's document: occurrences in one design, each part built from
    /// its own script (read back from its directory), each placed by the
    /// board's transform. The script is kept beside the part's, `sent.py`, for a
    /// sub-assembly above to run in a component of its own.
    fn run_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
        std::fs::create_dir_all(out_dir).map_err(RunError::Io)?;
        let out = out_dir.canonicalize().map_err(RunError::Io)?;
        std::fs::create_dir_all(&self.parts).map_err(RunError::Io)?;
        let script = assembly_script(a, &out, &self.parts)
            .map_err(|e| RunError::Incomplete(e.to_string()))?;
        let first = self
            .sent
            .borrow_mut()
            .entry(out.clone())
            .or_insert_with(|| a.name.clone())
            .clone();
        let file = if first == a.name {
            String::from("sent.py")
        } else {
            format!("sent-{}.py", a.name)
        };
        std::fs::write(out.join(file), &script).map_err(RunError::Io)?;
        let reply = self
            .worker
            .borrow_mut()
            .send(&script, BUILD_TIMEOUT)
            .map_err(|e| RunError::Incomplete(e.to_string()))?;
        if !reply.ok() {
            return Err(RunError::Incomplete(format!(
                "{:?}\n{}",
                reply.error(),
                reply.stderr()
            )));
        }
        Ok(reply.results())
    }

    fn draws(&self) -> bool {
        false
    }

    fn drafts(&self) -> bool {
        false
    }

    /// The script writes one per step, as the emitter names it.
    fn step_file(&self, out_dir: &Path, feature: &str) -> Option<PathBuf> {
        Some(out_dir.join(format!("{feature}.step")))
    }
}

impl Oracle<Cad, Board> for Fusion {
    type Input = Plan;
    type Error = RealiseError;

    /// Only whether the script ran. Fusion's `isValid` is the reference's
    /// liveness at most, not the geometry (T5 rulings on cad-core-034-R2,
    /// ruling 1); validity on Fusion is the board's own reads: `isSolid` and
    /// closed shells, the Euler ledger, volume against the prediction,
    /// `cad-inspect` on the tip's STEP.
    fn validity(&self) -> Validity {
        Validity::RegenerationOnly
    }

    /// The body built, and a fact for each feature on the board up to `upto`
    /// whose counts balance; a script that did not run to its end is a fact
    /// of nothing.
    fn realise(
        &mut self,
        board: &Board,
        plan: &Plan,
        upto: Cursor,
    ) -> Result<Realised<Cad>, RealiseError> {
        std::fs::create_dir_all(&self.out_dir).map_err(|e| {
            RealiseError::Fusion(FusionError::NotReachable(format!(
                "{}: {e}",
                self.out_dir.display()
            )))
        })?;
        let script = body_script(&plan.body, &self.out_dir).map_err(RealiseError::Unemittable)?;
        let reply = self
            .worker
            .send(&script, BUILD_TIMEOUT)
            .map_err(RealiseError::Fusion)?;
        let results = reply.results();
        let facts = if reply.ok() {
            plan.labels
                .iter()
                .zip(&plan.body.features)
                .filter_map(|(label, f)| {
                    let id = board.find(label).filter(|id| board.visible(*id, upto))?;
                    board.built_fact(id, reported(&results, f.name())?).ok()
                })
                .collect()
        } else {
            Vec::new()
        };
        self.reply = Some(reply);
        Ok(facts)
    }

    fn resolve(&self, _: &Board, _: Key<NodeKind>, _: Cursor) -> Option<<Cad as Schema>::Resolved> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_steps_counts_balance_into_a_genus_or_are_no_fact() {
        let mut r = std::collections::BTreeMap::new();
        // the plate with its hole, as a kernel without seams would count it
        for (k, v) in [
            ("vertices", 10),
            ("edges", 14),
            ("faces", 7),
            ("wires", 10),
            ("shells", 1),
            ("solids", 1),
        ] {
            r.insert(format!("feature.hole.{k}"), v.to_string());
        }
        let f = reported(&r, "hole").unwrap();
        assert_eq!((f.euler.genus, f.solids), (1, 1));
        // ring edges counted with no vertex of their own balance to a
        // genus that is not the plate's: a fact the board will contradict
        r.insert("feature.hole.vertices".to_owned(), "8".to_owned());
        assert_eq!(reported(&r, "hole").map(|f| f.euler.genus), Some(2));
        r.insert("feature.hole.vertices".to_owned(), "9".to_owned());
        assert_eq!(reported(&r, "hole"), None);
        assert_eq!(reported(&r, "pad"), None);
    }
}
