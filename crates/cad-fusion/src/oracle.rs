//! The Fusion oracle, a stub (T5.3 step 3): the board's `Oracle` over the
//! transport, which runs one script only, the spike's (the plate's pad and
//! hole written by hand, `substrate/fusion/spike-plate.py`), and realises
//! a fact for each of its steps the board holds, read from the B-rep counts
//! the script reports. The emitter that writes a script from the lowered
//! document model is T5.4's; until then the input is nothing but the board.

use std::path::{Path, PathBuf};
use std::time::Duration;

use cad_board::api::{
    board::{Board, Cad, Facts, NodeKind},
    core::{Cursor, Key, Oracle, Order, Realised, Schema, Validity},
    ledger::Euler,
};

use crate::reply::Reply;
use crate::worker::{FusionError, Worker};

/// The spike's script, as written by hand.
pub fn spike_script() -> &'static str {
    include_str!("../../../substrate/fusion/spike-plate.py")
}

/// The steps the spike makes, by the names the plate's source gives them.
const SPIKE_STEPS: [&str; 2] = ["pad", "hole"];

/// How long the spike may take.
const SPIKE_TIMEOUT: Duration = Duration::from_secs(120);

/// Fusion as the board's oracle: each realise one run of the spike through
/// `worker`, its STEP written into `out_dir`; the reply kept.
pub struct Fusion {
    worker: Worker,
    out_dir: PathBuf,
    reply: Option<Reply>,
}

impl Fusion {
    pub fn new(worker: Worker, out_dir: &Path) -> Fusion {
        Fusion {
            worker,
            out_dir: out_dir.to_path_buf(),
            reply: None,
        }
    }

    /// The reply the last realise read its facts from.
    pub fn reply(&self) -> Option<&Reply> {
        self.reply.as_ref()
    }
}

/// A step's counts as the script reported them under `feature.<name>`,
/// where they balance into a genus: V − E + 2F − L = 2(S − G).
fn reported(r: &std::collections::BTreeMap<String, String>, name: &str) -> Option<Facts> {
    let n = |k: &str| r.get(&format!("feature.{name}.{k}"))?.parse::<u32>().ok();
    let (v, e, f, l, s) = (
        n("vertices")?,
        n("edges")?,
        n("faces")?,
        n("loops")?,
        n("shells")?,
    );
    let lhs = i64::from(v)
        .checked_sub(i64::from(e))?
        .checked_add(i64::from(f).checked_mul(2)?)?
        .checked_sub(i64::from(l))?;
    let twice = i64::from(s).checked_mul(2)?.checked_sub(lhs)?;
    if twice < 0 || twice % 2 != 0 {
        return None;
    }
    Some(Facts {
        solids: n("lumps")?,
        euler: Euler {
            vertices: v,
            edges: e,
            faces: f,
            loops: l,
            shells: s,
            genus: u32::try_from(twice.checked_div(2)?).ok()?,
        },
    })
}

impl Oracle<Cad, Board> for Fusion {
    type Input = ();
    type Error = FusionError;

    /// Only whether the script ran. Fusion's `isValid` is the reference's
    /// liveness at most, not the geometry (T5 rulings on cad-core-034-R2,
    /// ruling 1); validity on Fusion is the board's own reads: `isSolid` and
    /// closed shells, the Euler ledger, volume against the prediction,
    /// `cad-inspect` on the tip's STEP.
    fn validity(&self) -> Validity {
        Validity::RegenerationOnly
    }

    /// The spike run, and a fact for each of its steps the board holds up
    /// to `upto` whose counts balance; a script that did not run to its end
    /// is a fact of nothing.
    fn realise(
        &mut self,
        board: &Board,
        _: &(),
        upto: Cursor,
    ) -> Result<Realised<Cad>, FusionError> {
        std::fs::create_dir_all(&self.out_dir)
            .map_err(|e| FusionError::NotReachable(format!("{}: {e}", self.out_dir.display())))?;
        let script = format!(
            "OUT = {}\n{}",
            serde_json::Value::String(self.out_dir.to_string_lossy().into_owned()),
            spike_script()
        );
        let reply = self.worker.send(&script, SPIKE_TIMEOUT)?;
        let results = reply.results();
        let facts = if reply.ok() {
            SPIKE_STEPS
                .iter()
                .filter_map(|name| {
                    let id = board.find(name).filter(|id| board.visible(*id, upto))?;
                    board.built_fact(id, reported(&results, name)?).ok()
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
            ("loops", 10),
            ("shells", 1),
            ("lumps", 1),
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

    #[test]
    fn the_spike_script_sets_out_and_reports_each_step() {
        let s = spike_script();
        assert!(s.contains("{OUT}/Part.step"));
        for step in SPIKE_STEPS {
            assert!(s.contains(&format!("{step}.name = \"{step}\"")), "{step}");
        }
    }
}
