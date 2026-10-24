//! The kernel as a build sees it (cad-asm-003 rulings 4 and 5): every call
//! counted against the build's kernel-call budget, and a body already run
//! answered from that run, by content.
//!
//! Every build has a budget: 200 kernel calls by default, 50 while it
//! rehearses at choice points, either overridden by `CAD_REHEARSAL_BUDGET`
//! or `build_file_within`; it is always reported as used/limit, and past it
//! the build fails saying so. A run is kept by its key, the BLAKE3 hash of
//! the lowered body (or assembly), itself a function of the board's content
//! hashes, with the substrate's schema hash it ran on (V&S DAG requirements,
//! content addressing; cad-asm-001 ruling 8), and the directory it wrote its
//! files to: a round that asks again of the same content in the same place
//! is answered from that run, not recomputed (one source, one kernel, one
//! result), and counted as shared (a fork before it ran it) or repeated (its
//! own earlier round did). A different directory is a different run: the
//! files must be written there.
//!
//! With `CAD_RUN_CACHE=on` a run also outlives its build, on disk beside
//! what it wrote: its report in `<out>/.cad-runs/<key>.run`, and the files it
//! wrote kept in a directory of their own, `<out>/.cad-runs/<key>/`, keyed by
//! the round's hash (cad-core-001 ruling 2). A later build asking the same
//! content on the same schema in the same place is answered from it, counted
//! as kept, while every kept file is there with its digest, and the files are
//! put back where the run wrote them: so every round of a multi-round build
//! is answered from disk, though a later round wrote over an earlier one's
//! document. Off by default, so that a build's kernel calls are its own and
//! tests and conformance count them alike; on for the MCP server
//! (cad-core-001 ruling 5; `Budget::kept_unless_off`).
//!
//! A feature's validity is a fact of its content (cad-core-000 ruling 1,
//! Law 14 as amended): it is read once per content hash and kept by it, here
//! and, with the run cache on, on disk.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use cad_board::api::core::Hash;

use cad_freecad::api::{Report as KernelReport, RunError};
use cad_lower::api::{assembly::Assembly, part::Body};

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
    kept: Cell<u32>,
    forks: Cell<usize>,
    schema: RefCell<Option<String>>,
    runs: RefCell<Vec<Run>>,
    /// Whether runs and validity are kept on disk (`CAD_RUN_CACHE=on`).
    disk: bool,
    /// Whether each round's facts are read from the STEP the run exported,
    /// not from the kernel's report (T5.2 step 4).
    from_step: bool,
    /// Each feature's validity by its content hash, by the directory built into.
    valid: RefCell<BTreeMap<PathBuf, BTreeMap<Hash, bool>>>,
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
            kept: Cell::new(0),
            forks: Cell::new(0),
            schema: RefCell::new(None),
            runs: RefCell::new(Vec::new()),
            disk: std::env::var("CAD_RUN_CACHE").is_ok_and(|v| v.trim() == "on"),
            from_step: false,
            valid: RefCell::new(BTreeMap::new()),
        }
    }

    /// The same budget, keeping runs on disk whatever `CAD_RUN_CACHE` says.
    #[cfg(test)]
    pub(crate) fn kept_on_disk(mut self) -> Budget {
        self.disk = true;
        self
    }

    /// The same budget, keeping runs on disk unless `CAD_RUN_CACHE=off`
    /// (the MCP server's, cad-core-001 ruling 5).
    pub(crate) fn kept_unless_off(mut self) -> Budget {
        self.disk = std::env::var("CAD_RUN_CACHE").map_or(true, |v| v.trim() != "off");
        self
    }

    /// The same budget, each round's facts read from the STEP the run
    /// exported (T5.2 step 4).
    pub(crate) fn facts_from_step(mut self) -> Budget {
        self.from_step = true;
        self
    }

    /// The rounds answered from a run an earlier build kept on disk.
    pub(crate) fn kept(&self) -> u32 {
        self.kept.get()
    }

    /// What is known of a feature's validity by its content hash, in `dir`.
    pub(crate) fn validity(&self, dir: &Path, h: Hash) -> Option<bool> {
        self.load_validity(dir);
        self.valid.borrow().get(dir)?.get(&h).copied()
    }

    /// A feature's validity as read, by its content hash, in `dir`.
    pub(crate) fn record_validity(&self, dir: &Path, h: Hash, valid: bool) {
        self.load_validity(dir);
        let fresh = self
            .valid
            .borrow_mut()
            .entry(dir.to_path_buf())
            .or_default()
            .insert(h, valid)
            != Some(valid);
        if fresh && self.disk {
            let lines: String = self
                .valid
                .borrow()
                .get(dir)
                .map(|m| {
                    m.iter()
                        .map(|(k, v)| format!("{} {v}\n", k.hex()))
                        .collect()
                })
                .unwrap_or_default();
            let at = kept_dir(dir);
            // a validity not kept is read again: never a wrong answer
            let _ =
                std::fs::create_dir_all(&at).and_then(|()| std::fs::write(at.join("valid"), lines));
        }
    }

    /// The validity kept on disk for `dir`, read once.
    fn load_validity(&self, dir: &Path) {
        if !self.disk || self.valid.borrow().contains_key(dir) {
            return;
        }
        let mut m = BTreeMap::new();
        if let Ok(text) = std::fs::read_to_string(kept_dir(dir).join("valid")) {
            for line in text.lines() {
                if let Some((h, v)) = line.split_once(' ')
                    && let Some(h) = from_hex(h)
                {
                    m.insert(h, v == "true");
                }
            }
        }
        self.valid.borrow_mut().insert(dir.to_path_buf(), m);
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
    key: Hash,
    schema: String,
    dir: PathBuf,
    content: String,
    report: KernelReport,
    fork: usize,
}

/// Where a directory's runs are kept on disk.
fn kept_dir(dir: &Path) -> PathBuf {
    dir.join(".cad-runs")
}

/// A hash from its 64 hex digits.
fn from_hex(hex: &str) -> Option<Hash> {
    if hex.len() != 64 {
        return None;
    }
    let mut bytes = [0u8; 32];
    for (i, b) in bytes.iter_mut().enumerate() {
        let at = i.checked_mul(2)?;
        *b = u8::from_str_radix(hex.get(at..at.checked_add(2)?)?, 16).ok()?;
    }
    Some(Hash::from_bytes(bytes))
}

/// Every file under `dir` but the kept runs, by its path relative to `dir`,
/// with its length and when it was last written.
fn files(dir: &Path) -> BTreeMap<PathBuf, (u64, std::time::SystemTime)> {
    let mut out = BTreeMap::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p == kept_dir(dir) {
                continue;
            }
            match e.metadata() {
                Ok(m) if m.is_dir() => todo.push(p),
                Ok(m) => {
                    if let (Ok(rel), Ok(t)) = (p.strip_prefix(dir), m.modified()) {
                        out.insert(rel.to_path_buf(), (m.len(), t));
                    }
                }
                Err(_) => {}
            }
        }
    }
    out
}

/// The BLAKE3 digest of a file's bytes, if it can be read.
fn digest(path: &Path) -> Option<Hash> {
    std::fs::read(path).ok().map(|b| Hash::of(&b))
}

/// A report value as one line of a kept run.
fn escape(v: &str) -> String {
    v.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
}

fn unescape(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

/// A run kept on disk: the schema it ran on, the files it wrote with their
/// digests (kept in the round's own directory), and what the kernel reported.
struct Kept {
    schema: String,
    files: Vec<(PathBuf, Hash)>,
    report: KernelReport,
}

impl Kept {
    fn write(&self, at: &Path) -> std::io::Result<()> {
        let mut text = format!("schema {}\n", escape(&self.schema));
        for (p, h) in &self.files {
            text.push_str(&format!(
                "file {}\t{}\n",
                escape(&p.to_string_lossy()),
                h.hex()
            ));
        }
        for (k, v) in &self.report {
            text.push_str(&format!("fact {}\t{}\n", escape(k), escape(v)));
        }
        if let Some(parent) = at.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(at, text)
    }

    fn read(at: &Path) -> Option<Kept> {
        let text = std::fs::read_to_string(at).ok()?;
        let mut kept = Kept {
            schema: String::new(),
            files: Vec::new(),
            report: KernelReport::new(),
        };
        for line in text.lines() {
            let (tag, rest) = line.split_once(' ')?;
            match tag {
                "schema" => kept.schema = unescape(rest),
                "file" => {
                    let (p, h) = rest.split_once('\t')?;
                    kept.files.push((PathBuf::from(unescape(p)), from_hex(h)?));
                }
                "fact" => {
                    let (k, v) = rest.split_once('\t')?;
                    kept.report.insert(unescape(k), unescape(v));
                }
                _ => return None,
            }
        }
        Some(kept)
    }

    /// Whether every file it wrote is kept in `round` as it wrote it.
    fn current(&self, round: &Path) -> bool {
        self.files
            .iter()
            .all(|(p, h)| digest(&round.join(p)) == Some(*h))
    }

    /// Its files put back into `dir` from `round`, where they differ.
    fn restore(&self, round: &Path, dir: &Path) -> std::io::Result<()> {
        for (p, h) in &self.files {
            let to = dir.join(p);
            if digest(&to) == Some(*h) {
                continue;
            }
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(round.join(p), &to)?;
        }
        Ok(())
    }
}

/// The files a run wrote into `dir`, kept in `round`.
fn keep_files(files: &[(PathBuf, Hash)], dir: &Path, round: &Path) -> std::io::Result<()> {
    for (p, _) in files {
        let to = round.join(p);
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(dir.join(p), to)?;
    }
    Ok(())
}

/// The schema the installed kernel runs on, without running a body (probed
/// once per version and cached by cad-freecad).
fn live_schema() -> Option<String> {
    cad_freecad::api::substrate(false).ok().map(|s| s.schema)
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
    /// Whether the build's facts are read from the STEP each run exported.
    pub(crate) fn facts_from_step(&self) -> bool {
        self.budget.from_step
    }

    /// What is known of a feature's validity by its content hash, in `dir`.
    pub(crate) fn validity(&self, dir: &Path, h: Hash) -> Option<bool> {
        self.budget.validity(dir, h)
    }

    /// A feature's validity as read, by its content hash, in `dir`.
    pub(crate) fn record_validity(&self, dir: &Path, h: Hash, valid: bool) {
        self.budget.record_validity(dir, h, valid);
    }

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
        let key = Hash::of(content.as_bytes());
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
        let kept_at = kept_dir(dir).join(format!("{}.run", key.hex()));
        let round = kept_dir(dir).join(key.hex());
        if self.budget.disk
            && let Some(kept) = Kept::read(&kept_at)
            && schema
                .clone()
                .or_else(live_schema)
                .is_some_and(|s| s == kept.schema)
            && kept.current(&round)
            && kept.restore(&round, dir).is_ok()
        {
            self.budget
                .kept
                .set(self.budget.kept.get().saturating_add(1));
            *self.budget.schema.borrow_mut() = Some(kept.schema.clone());
            self.budget.runs.borrow_mut().push(Run {
                key,
                schema: kept.schema,
                dir: dir.to_path_buf(),
                content,
                report: kept.report.clone(),
                fork: self.fork,
            });
            return Ok(kept.report);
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
        let before = self.budget.disk.then(|| files(dir));
        let report = run()?;
        let ran_on = report.get("substrate.schema").cloned().unwrap_or_default();
        if let Some(before) = before {
            // the files this run wrote: new, or changed since before it
            let written = files(dir)
                .into_iter()
                .filter(|(p, m)| before.get(p) != Some(m))
                .filter_map(|(p, _)| digest(&dir.join(&p)).map(|h| (p, h)))
                .collect();
            let kept = Kept {
                schema: ran_on.clone(),
                files: written,
                report: report.clone(),
            };
            // a run not kept is run again: never a wrong answer
            let _ = std::fs::remove_dir_all(&round);
            if keep_files(&kept.files, dir, &round).is_ok() {
                let _ = kept.write(&kept_at);
            }
        }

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
        let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
        let r = cad_vocab::api::check::check(
            "xy sketch s :at 0 mm\n  origin 10 mm 10 mm rect\nend-sketch\ns 5 mm pad :as p\n",
            &lexicon,
        );
        let mut b = cad_lower::api::lower::lower(r.board(), r.program()).unwrap();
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

    /// A kernel that writes a document into the directory and reports the
    /// installed kernel's schema, counting its calls.
    struct Writes(Cell<u32>, String);

    impl Kernel for Writes {
        fn run(&self, body: &Body, dir: &Path) -> Result<Report, RunError> {
            self.0.set(self.0.get() + 1);
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join("Part.FCStd"), format!("{body:?}")).unwrap();
            let mut r = Report::new();
            r.insert("substrate.schema".to_owned(), self.1.clone());
            r.insert("body.note".to_owned(), "a\tb\nc".to_owned());
            Ok(r)
        }
    }

    /// With the run cache on disk, a later build of the same content into
    /// the same place on the same schema is answered from the run kept there
    /// (no call), while the document it wrote is as it wrote it; a document
    /// changed since is run again. Validity is kept by content hash too.
    #[test]
    fn a_run_kept_on_disk_answers_a_later_build_while_its_files_are_unchanged() {
        let Some(schema) = live_schema() else {
            return; // no kernel installed: nothing to key a kept run by
        };
        let dir = std::env::temp_dir().join(format!("cad-runs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let k = Writes(Cell::new(0), schema);
        let first = Budget::new(5).kept_on_disk();
        let r1 = first.fork(&k).run(&body("Part"), &dir).unwrap();
        assert_eq!(k.0.get(), 1);
        // a later build, in a fresh budget
        let later = Budget::new(5).kept_on_disk();
        let r2 = later.fork(&k).run(&body("Part"), &dir).unwrap();
        assert_eq!((k.0.get(), later.kept(), later.used().0), (1, 1, 0));
        assert_eq!(
            r1, r2,
            "the report as the kernel gave it, tabs and newlines too"
        );
        // the document written over by a later round: answered from the
        // round's own directory, the document put back as the round wrote it
        std::fs::write(dir.join("Part.FCStd"), "written over").unwrap();
        let again = Budget::new(5).kept_on_disk();
        again.fork(&k).run(&body("Part"), &dir).unwrap();
        assert_eq!((k.0.get(), again.kept()), (1, 1));
        assert_eq!(
            std::fs::read_to_string(dir.join("Part.FCStd")).unwrap(),
            format!("{:?}", body("Part"))
        );
        // a kept file changed in the round's directory: run again
        let round =
            kept_dir(&dir).join(Hash::of(format!("body {:?}", body("Part")).as_bytes()).hex());
        std::fs::write(round.join("Part.FCStd"), "edited").unwrap();
        let edited = Budget::new(5).kept_on_disk();
        edited.fork(&k).run(&body("Part"), &dir).unwrap();
        assert_eq!((k.0.get(), edited.kept()), (2, 0));
        // without the cache on, a fresh budget runs it
        let off = Budget::new(5);
        off.fork(&k).run(&body("Part"), &dir).unwrap();
        assert_eq!(k.0.get(), 3);
        // a feature's validity by its content hash outlives the build too
        let h = Hash::of(b"a feature");
        first.record_validity(&dir, h, true);
        assert_eq!(Budget::new(5).kept_on_disk().validity(&dir, h), Some(true));
        assert_eq!(Budget::new(5).validity(&dir, h), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// cad-core-001 ruling 2: a build of two rounds into one directory, the
    /// second writing over the first's document, is answered from disk in
    /// both rounds by a later build, each round from its own directory.
    #[test]
    fn every_round_of_a_multi_round_build_is_answered_from_disk() {
        let Some(schema) = live_schema() else {
            return; // no kernel installed: nothing to key a kept run by
        };
        let dir = std::env::temp_dir().join(format!("cad-rounds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let k = Writes(Cell::new(0), schema);
        let first = Budget::new(5).kept_on_disk();
        let fork = first.fork(&k);
        fork.run(&body("Round1"), &dir).unwrap();
        fork.run(&body("Round2"), &dir).unwrap();
        assert_eq!(k.0.get(), 2);
        let later = Budget::new(5).kept_on_disk();
        let fork = later.fork(&k);
        fork.run(&body("Round1"), &dir).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("Part.FCStd")).unwrap(),
            format!("{:?}", body("Round1"))
        );
        fork.run(&body("Round2"), &dir).unwrap();
        assert_eq!((k.0.get(), later.kept(), later.used().0), (2, 2, 0));
        assert_eq!(
            std::fs::read_to_string(dir.join("Part.FCStd")).unwrap(),
            format!("{:?}", body("Round2"))
        );
        let _ = std::fs::remove_dir_all(&dir);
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
