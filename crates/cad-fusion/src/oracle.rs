//! The Fusion oracle (T5.4): the board's `Oracle` over the transport. Each
//! realise is one run of the emitted script, and a fact for each feature the
//! board holds, read from the B-rep counts the script reports for it, the
//! timeline rolled back to it (T5 rulings on cad-core-011, OQ2).

use std::path::{Path, PathBuf};
use std::time::Duration;

use cad_board::api::{
    board::{Board, Cad, Facts, NodeKind},
    core::{Cursor, Key, Oracle, Order, Realised, Schema, Validity},
    ledger::Euler,
};

use cad_lower::api::part::Body;

use crate::emit::{Unemittable, body_script};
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
        let step = self.out_dir.join(format!("{}.step", plan.body.name));
        let script = body_script(&plan.body, &step).map_err(RealiseError::Unemittable)?;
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
}
