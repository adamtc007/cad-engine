//! The kernel as a build sees it (cad-asm-003 rulings 4 and 5): every call
//! counted against the build's kernel-call budget, and a body already run
//! answered from that run, by content.
//!
//! Every build has a budget: 200 kernel calls by default, 50 while it
//! rehearses at choice points, either overridden by `CAD_REHEARSAL_BUDGET`
//! or `build_file_within`; it is always reported as used/limit, and past it
//! the build fails saying so. A run is kept by its key, the hash of the
//! lowered body (or assembly) with the substrate's schema hash it ran on
//! (V&S DAG requirements, content addressing; FNV-1a 64 until the board
//! core takes a proper hash, cad-asm-001 ruling 8), and the directory it
//! wrote its files to: a round that asks again of the same content in the
//! same place is answered from that run, not recomputed (one source, one
//! kernel, one result), and counted as shared (a fork before it ran it) or
//! repeated (its own earlier round did). A different directory is a
//! different run: the files must be written there.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

use cad_freecad::api::{Report as KernelReport, RunError};
use cad_lower::api::{Assembly, Body};

use crate::kernel::Kernel;

/// Kernel calls per build unless the build says otherwise.
pub(crate) const DEFAULT_BUDGET: u32 = 200;

/// Kernel calls per build while rehearsing at choice points, unless the
/// build says otherwise.
pub(crate) const REHEARSAL_BUDGET: u32 = 50;

/// The build's kernel-call budget and its runs: the calls made, the most
/// allowed where the build gave a number, whether it has rehearsed (which
/// sets the default), whether a call was refused for it, the rounds served
/// from earlier runs, and the runs themselves.
pub(crate) struct Budget {
    used: Cell<u32>,
    explicit: Option<u32>,
    rehearsing: Cell<bool>,
    exceeded: Cell<bool>,
    shared: Cell<u32>,
    repeated: Cell<u32>,
    forks: Cell<usize>,
    schema: RefCell<Option<String>>,
    runs: RefCell<Vec<Run>>,
}

impl Budget {
    /// A budget of `limit` calls whatever the build is.
    pub(crate) fn new(limit: u32) -> Budget {
        Budget::with(Some(limit))
    }

    fn with(explicit: Option<u32>) -> Budget {
        Budget {
            used: Cell::new(0),
            explicit,
            rehearsing: Cell::new(false),
            exceeded: Cell::new(false),
            shared: Cell::new(0),
            repeated: Cell::new(0),
            forks: Cell::new(0),
            schema: RefCell::new(None),
            runs: RefCell::new(Vec::new()),
        }
    }

    /// What `CAD_REHEARSAL_BUDGET` says (a whole number), else the default
    /// for the build.
    pub(crate) fn from_env() -> Budget {
        Budget::with(
            std::env::var("CAD_REHEARSAL_BUDGET")
                .ok()
                .and_then(|v| v.trim().parse().ok()),
        )
    }

    /// The build rehearses: the default is the rehearsal budget.
    pub(crate) fn rehearsing(&self) {
        self.rehearsing.set(true);
    }

    pub(crate) fn limit(&self) -> u32 {
        self.explicit.unwrap_or(if self.rehearsing.get() {
            REHEARSAL_BUDGET
        } else {
            DEFAULT_BUDGET
        })
    }

    /// The calls made, and the most allowed.
    pub(crate) fn used(&self) -> (u32, u32) {
        (self.used.get(), self.limit())
    }

    /// Whether a call was refused for the budget.
    pub(crate) fn exceeded(&self) -> bool {
        self.exceeded.get()
    }

    /// The rounds served from earlier runs: shared with a fork before, and
    /// repeated of the round's own.
    pub(crate) fn served(&self) -> (u32, u32) {
        (self.shared.get(), self.repeated.get())
    }

    /// The kernel for the next fork (a plain build is one): its calls
    /// counted here.
    pub(crate) fn fork<'a>(&'a self, kernel: &'a dyn Kernel) -> Counted<'a> {
        let fork = self.forks.get();
        self.forks.set(fork.saturating_add(1));
        Counted {
            kernel,
            budget: self,
            fork,
            calls: Cell::new(0),
            shared: Cell::new(0),
            repeated: Cell::new(0),
        }
    }
}

/// A run kept: its content's key, the schema it ran on, the directory it
/// wrote to, the content itself (a key is confirmed against it), what the
/// kernel reported, and the fork that ran it.
struct Run {
    key: u64,
    schema: String,
    dir: PathBuf,
    content: String,
    report: KernelReport,
    fork: usize,
}

/// FNV-1a 64 over the text.
fn hash(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The kernel as one fork sees it: each call counted against the budget, a
/// run already made answered from that run.
pub(crate) struct Counted<'a> {
    kernel: &'a dyn Kernel,
    budget: &'a Budget,
    fork: usize,
    calls: Cell<u32>,
    shared: Cell<u32>,
    repeated: Cell<u32>,
}

impl Counted<'_> {
    /// Its calls made, and its rounds served shared and repeated.
    pub(crate) fn counts(&self) -> (u32, u32, u32) {
        (self.calls.get(), self.shared.get(), self.repeated.get())
    }

    /// The content `content` run into `dir`: answered from a run of the same
    /// key on the same schema into the same place, else run (if the budget
    /// allows) and kept.
    fn call(
        &self,
        content: String,
        dir: &Path,
        run: &dyn Fn() -> Result<KernelReport, RunError>,
    ) -> Result<KernelReport, RunError> {
        let key = hash(&content);
        let schema = self.budget.schema.borrow().clone();
        if let Some(r) = self.budget.runs.borrow().iter().find(|r| {
            r.key == key
                && Some(&r.schema) == schema.as_ref()
                && r.dir == dir
                && r.content == content
        }) {
            let (mine, all) = if r.fork < self.fork {
                (&self.shared, &self.budget.shared)
            } else {
                (&self.repeated, &self.budget.repeated)
            };
            mine.set(mine.get().saturating_add(1));
            all.set(all.get().saturating_add(1));
            return Ok(r.report.clone());
        }
        if self.budget.used.get() >= self.budget.limit() {
            self.budget.exceeded.set(true);
            return Err(RunError::Incomplete(
                "the kernel-call budget is spent".to_owned(),
            ));
        }
        self.budget
            .used
            .set(self.budget.used.get().saturating_add(1));
        self.calls.set(self.calls.get().saturating_add(1));
        let report = run()?;
        let ran_on = report.get("substrate.schema").cloned().unwrap_or_default();
        *self.budget.schema.borrow_mut() = Some(ran_on.clone());
        self.budget.runs.borrow_mut().push(Run {
            key,
            schema: ran_on,
            dir: dir.to_path_buf(),
            content,
            report: report.clone(),
            fork: self.fork,
        });
        Ok(report)
    }
}

impl Kernel for Counted<'_> {
    fn run(&self, body: &Body, out_dir: &Path) -> Result<KernelReport, RunError> {
        self.call(format!("body {body:?}"), out_dir, &|| {
            self.kernel.run(body, out_dir)
        })
    }

    fn render(&self, body: &Body, out_dir: &Path) -> Result<KernelReport, RunError> {
        self.kernel.render(body, out_dir)
    }

    fn run_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<KernelReport, RunError> {
        self.call(format!("assembly {a:?}"), out_dir, &|| {
            self.kernel.run_assembly(a, out_dir)
        })
    }

    fn render_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<KernelReport, RunError> {
        self.kernel.render_assembly(a, out_dir)
    }

    fn draws(&self) -> bool {
        self.kernel.draws()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_freecad::api::Report;

    /// A kernel that only counts and reports a schema.
    struct Stub(Cell<u32>);

    impl Kernel for Stub {
        fn run(&self, _: &Body, _: &Path) -> Result<Report, RunError> {
            self.0.set(self.0.get() + 1);
            let mut r = Report::new();
            r.insert("substrate.schema".to_owned(), "s1".to_owned());
            Ok(r)
        }
    }

    fn body(name: &str) -> Body {
        let lexicon = cad_vocab::api::Lexicon::base().unwrap();
        let r = cad_vocab::api::check(
            "xy sketch s :at 0 mm\n  origin 10 mm 10 mm rect\nend-sketch\ns 5 mm pad :as p\n",
            &lexicon,
        );
        let mut b = cad_lower::api::lower(r.board(), r.program()).unwrap();
        b.name = name.to_owned();
        b
    }

    /// The same body into the same directory is answered from its run,
    /// repeated within a fork and shared across forks; another body, or the
    /// same into another directory, is run; past the limit a call is
    /// refused and the budget says so.
    #[test]
    fn an_unchanged_body_is_answered_from_its_run_and_the_budget_holds() {
        let stub = Stub(Cell::new(0));
        let budget = Budget::new(3);
        let first = budget.fork(&stub);
        let a = Path::new("/tmp/a");
        first.run(&body("Part"), a).unwrap();
        first.run(&body("Part"), a).unwrap();
        assert_eq!(first.counts(), (1, 0, 1));
        let second = budget.fork(&stub);
        second.run(&body("Part"), a).unwrap();
        second.run(&body("Other"), a).unwrap();
        second.run(&body("Part"), Path::new("/tmp/b")).unwrap();
        assert_eq!(second.counts(), (2, 1, 0));
        assert_eq!(stub.0.get(), 3);
        assert_eq!(budget.used(), (3, 3));
        assert!(second.run(&body("Third"), a).is_err());
        assert!(budget.exceeded());
        assert_eq!(budget.served(), (1, 1));
    }

    /// The default is 200, or 50 once the build rehearses; a number given
    /// stands either way.
    #[test]
    fn every_build_has_a_budget() {
        let b = Budget::with(None);
        assert_eq!(b.used(), (0, DEFAULT_BUDGET));
        b.rehearsing();
        assert_eq!(b.used(), (0, REHEARSAL_BUDGET));
        let given = Budget::new(7);
        given.rehearsing();
        assert_eq!(given.used(), (0, 7));
    }
}
