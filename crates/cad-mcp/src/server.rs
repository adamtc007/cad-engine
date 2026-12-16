//! The server: tools over the checker and the execution loop. They read
//! source files and never write one; `export` writes only the file it is
//! told to, `render` only returns a picture.

use cad_board::api::core::Order;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

use cad_board::api::core::Cursor;
use cad_board::api::ledger::KernelProfile;
use cad_engine::api::build::{brief_delta, brief_list, check_design, check_design_on};
use cad_vocab::api::{
    brief::{
        domain::{designs_of, later_version, listed_with_designs, nouns, started},
        print::Asking,
    },
    check::check as check_source,
    lexicon::Lexicon,
};
use rmcp::{
    ErrorData as McpError, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::answer;

#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct VocabularyArgs {
    /// Only the words of this pack (`sketch`, `feature`, `datum`, `reference`,
    /// `interface`, `assembly`, `drawing` or `library`, a file's own by its
    /// name, or a library's it brings in by the library's);
    /// all words if omitted.
    pub(crate) domain: Option<String>,
    /// A `.cad` source file whose own definitions are served too, under the
    /// file's name as their pack (`housing.cad`'s under `housing`).
    pub(crate) path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct PathArgs {
    /// Path of a `.cad` source file, absolute or relative to the server's working directory.
    pub(crate) path: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct CheckArgs {
    /// Path of a `.cad` source file, absolute or relative to the server's working directory.
    pub(crate) path: String,
    /// The kernel profile the board predicts on: `occt` (a periodic face has a seam) or `unseamed` (it has none). Asked for, the answer names it and gives each feature's predicted counts; not asked for, the board predicts on OCCT's.
    pub(crate) profile: Option<String>,
    /// On a brief: a section of the V&S its product names, by number (`4.1`), or `nothing`.
    /// Answered with the list alone: the statements resting on that section (and on the
    /// sections under it) and the modules whose capability does; or, for `nothing`, the
    /// statements that say neither what they rest on nor what was chosen.
    #[serde(default)]
    pub(crate) rests_on: Option<String>,
    /// On a brief: answered with the list alone, each thing chosen (`:chosen`) with its text.
    #[serde(default)]
    pub(crate) chosen: Option<bool>,
    /// On a brief, or a drawn design that brings one in: the path of another version of the
    /// V&S its product names. Answered with the delta alone: one line for each section (its
    /// number and heading, how it reads, how many statements rest on it and, of a design, how
    /// many are drawn under it); the whole, with `in_full`. On a design made from a domain, it
    /// also takes the path of another version of that domain (a `.cad` file): answered with
    /// the domain's delta, statement by statement, with the design's statements at each path.
    #[serde(default)]
    pub(crate) against: Option<String>,
    /// With `against`: the whole delta (each section that reads differently with the
    /// statements resting on it, those gone, those new) instead of one line for each section.
    #[serde(default)]
    pub(crate) in_full: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct DomainArgs {
    /// Path of a domain's `.cad` file (`define <name> :kind domain`, a file under
    /// `domains/`), absolute or relative to the project root.
    pub(crate) path: String,
    /// A new design's name (`skiff`, `proa-20`): the answer carries, under `start`, the
    /// text of a design made from this domain under that root, and the file to write it
    /// to (`briefs/<name>.cad`). The server never writes it.
    #[serde(default)]
    pub(crate) start: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct LegalMovesArgs {
    /// Path of a `.cad` source file, absolute or relative to the server's working directory.
    pub(crate) path: String,
    /// Where on the history: the label of a sketch or feature (the position just after it),
    /// `start`, or `end`. The end if omitted. A cursor naming a node that holds a `?`, or a
    /// `tbd` part, is inside a hole: the answer says what would fill it.
    pub(crate) cursor: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct OutlineArgs {
    /// Path of a `.cad` source file, absolute or relative to the server's working directory.
    pub(crate) path: String,
    /// The scope path of the node to read from (`cap-1.cap`, `outline.3`); the whole design
    /// if omitted.
    pub(crate) at: Option<String>,
    /// A kernel element to locate, as `feature:Element` (`lead-in:Face15`): the answer's
    /// `located` is the path of the named node that holds it, else of the feature whose
    /// shape it is in.
    pub(crate) element: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct ExportArgs {
    /// Path of a `.cad` source file, absolute or relative to the server's working directory.
    pub(crate) path: String,
    /// What to write: `step`, `stl` or `fcstd` (the finished part, headless), `dxf`
    /// (a sheet, headless), `svg` or `pdf` (a sheet, by the GUI's renderer).
    pub(crate) format: String,
    /// The sheet to write, by the name the source gives it; needed only where
    /// the source has more than one.
    #[serde(default)]
    pub(crate) sheet: Option<String>,
    /// Where to write it, absolute or relative to the project root.
    pub(crate) to: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct RenderArgs {
    /// Path of a `.cad` source file, absolute or relative to the server's working directory.
    pub(crate) path: String,
    /// The sheet (drawn by the GUI's renderer) or the view (its own projection,
    /// headless) to draw, by the name the source gives it; on a brief, a sheet
    /// by a name `check` lists under `brief_sheets`.
    pub(crate) name: String,
}

#[derive(Clone, Debug)]
pub struct CadServer {
    tool_router: ToolRouter<Self>,
    paths: Arc<Paths>,
    kernel: Held,
    /// Whether a design is built into a directory of its own with the disk
    /// cache on (the server's, cad-core-001 ruling 5), or into a scratch
    /// directory each call with it as `CAD_RUN_CACHE` says (the tests').
    kept: bool,
}

/// The one headless worker the server holds across calls (cad-asm-000
/// ruling 4): `build`, `interfaces`, `export`, `render` and `bom` all run in
/// it; it is stopped after five minutes idle and started again, and started
/// again after a protocol error, each said in the answer's `worker`.
#[derive(Clone, Default)]
struct Held(Arc<cad_engine::api::build::Persistent>);

impl std::fmt::Debug for Held {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Held(the server's worker)")
    }
}

/// Where a relative `path` is looked for: the **project root**, then the
/// server's working directory; and the only place a path may lead
/// (cad-asm-007 ruling 3): every path, read or written, absolute or relative,
/// must lie inside the project root once `..` and links are followed, and
/// one outside it is an error answer.
///
/// The project root is fixed by the first absolute path the session uses
/// that lies in a project: the nearest ancestor of that file holding a
/// `.git`, else the nearest holding a `Cargo.toml`. Until then the base is
/// the working directory's own project root, or the working directory where
/// it is in none. Later absolute paths do not move it.
#[derive(Debug)]
struct Paths {
    cwd: PathBuf,
    /// `None` until an absolute path in a project is seen; then the root.
    root: Mutex<Option<PathBuf>>,
    /// The repository the server was built from (`CAD_MCP_REPO`), empty
    /// where the build ran outside one: whose domains `conduct` lists until
    /// a path has fixed the root (cad-core-089).
    built: PathBuf,
}

/// The project root of `file`: the nearest ancestor with `.git`, else with `Cargo.toml`.
pub(crate) fn project_root(file: &Path) -> Option<PathBuf> {
    within(file.parent()?)
}

/// The nearest of `dir` and its ancestors with `.git`, else with `Cargo.toml`.
fn within(dir: &Path) -> Option<PathBuf> {
    [".git", "Cargo.toml"].iter().find_map(|marker| {
        dir.ancestors()
            .find(|d| d.join(marker).exists())
            .map(Path::to_path_buf)
    })
}

/// `path` with `.` and `..` taken out and links followed as far as it
/// exists; what does not exist yet (a file to write) is kept as written
/// below its nearest existing ancestor. `None` where a `..` would climb
/// past what exists, which no file to write needs.
fn normalised(path: &Path) -> Option<PathBuf> {
    let existing = path.ancestors().find(|a| a.exists())?;
    let rest = path.strip_prefix(existing).ok()?;
    let mut out = existing.canonicalize().ok()?;
    for c in rest.components() {
        match c {
            std::path::Component::Normal(n) => out.push(n),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir
            | std::path::Component::RootDir
            | std::path::Component::Prefix(_) => return None,
        }
    }
    Some(out)
}

impl Paths {
    /// The project root the session's paths resolve in: the root once an
    /// absolute path has fixed it, else the working directory's own, else
    /// the working directory.
    fn base(&self) -> PathBuf {
        let root = self.root.lock().unwrap_or_else(PoisonError::into_inner);
        root.clone()
            .or_else(|| within(&self.cwd))
            .unwrap_or_else(|| self.cwd.clone())
    }

    /// The project whose domains `conduct` lists, and the heading that says
    /// which (cad-core-089; the dispatch's finding 3): the root once a path
    /// has fixed it; until then the repository the server was built from,
    /// named; where the build ran outside a repository, or it is gone, the
    /// base as `base` gives it.
    fn listed(&self) -> (PathBuf, String) {
        let fixed = self
            .root
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        match fixed {
            None if self.built.is_dir() => (
                self.built.clone(),
                format!(
                    "DOMAINS IN THE REPOSITORY THIS SERVER WAS BUILT FROM, {} (no path has fixed the project yet)",
                    self.built.display()
                ),
            ),
            Some(_) | None => (self.base(), "DOMAINS IN THIS PROJECT".to_owned()),
        }
    }

    fn resolve(&self, given: &str) -> Result<PathBuf, McpError> {
        let path = Path::new(given);
        let mut root = self.root.lock().unwrap_or_else(PoisonError::into_inner);
        let resolved = if path.is_absolute() {
            if root.is_none() {
                *root = project_root(path);
            }
            path.to_path_buf()
        } else {
            let first = root.as_deref().unwrap_or(&self.cwd);
            let found = root
                .iter()
                .map(PathBuf::as_path)
                .chain([self.cwd.as_path()])
                .map(|b| b.join(path))
                .find(|p| p.exists());
            // nothing exists: name the first place tried, so the error says where it looked
            found.unwrap_or_else(|| first.join(path))
        };
        let base = root
            .clone()
            .or_else(|| within(&self.cwd))
            .unwrap_or_else(|| self.cwd.clone());
        let inside = normalised(&base)
            .zip(normalised(&resolved))
            .is_some_and(|(b, p)| p.starts_with(b));
        if !inside {
            return Err(invalid(format!(
                "{given} is outside the project ({}): the server reads and writes only inside it",
                base.display()
            )));
        }
        Ok(resolved)
    }
}

impl Default for CadServer {
    fn default() -> Self {
        Self::new()
    }
}

impl CadServer {
    /// The server: a relative path from the working directory, each design
    /// built into a directory of its own with the disk cache on.
    pub fn new() -> Self {
        Self {
            kept: true,
            ..Self::with_cwd(std::env::current_dir().unwrap_or_default())
        }
    }

    /// A server that falls back to `cwd` for a relative path, building each
    /// call in a scratch directory, the disk cache as `CAD_RUN_CACHE` says
    /// (off unless it is on: the tests' server, cad-core-001 ruling 5).
    pub fn with_cwd(cwd: PathBuf) -> Self {
        // the start a newer build on disk is measured from (cad-core-063)
        STARTED.get_or_init(SystemTime::now);
        Self {
            tool_router: Self::tool_router(),
            paths: Arc::new(Paths {
                cwd,
                root: Mutex::new(None),
                built: PathBuf::from(env!("CAD_MCP_REPO")),
            }),
            kernel: Held::default(),
            kept: false,
        }
    }
}

#[cfg(feature = "test-fixtures")]
impl CadServer {
    /// The server, as far as `conduct` knows built from the repository at
    /// `repo` (cad-core-089): a test names a scratch repository, so that no
    /// test reads the owner's domains/. Test fixtures only.
    pub fn built_in(self, repo: PathBuf) -> Self {
        let root = self
            .paths
            .root
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        Self {
            paths: Arc::new(Paths {
                cwd: self.paths.cwd.clone(),
                root: Mutex::new(root),
                built: repo,
            }),
            ..self
        }
    }
}

fn fault(message: String) -> McpError {
    McpError::internal_error(message, None)
}

fn invalid(message: String) -> McpError {
    McpError::invalid_params(message, None)
}

fn read_source(path: &Path) -> Result<String, McpError> {
    std::fs::read_to_string(path)
        .map_err(|e| invalid(format!("cannot read {}: {e}", path.display())))
}

/// `cad-mcp inspect <file.step>` (T7.5): the `inspect` tool's answer on
/// stdout; the exit status 0, 1 where the file cannot be read or inspected,
/// 2 for a usage error.
pub fn inspect_cli(args: &[String]) -> i32 {
    let [file] = args else {
        eprintln!("usage: cad-mcp inspect <file.step>");
        return 2;
    };
    let Ok(src) = std::fs::read_to_string(file) else {
        eprintln!("inspect: cannot read {file}");
        return 1;
    };
    let v = answer::inspect(file, &src);
    println!("{}", text(&v));
    i32::from(v.get("error").is_some())
}

fn text(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"))
}

/// A fresh directory for the kernel's files; the source tree is never written.
fn scratch() -> Result<PathBuf, McpError> {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "cad-mcp-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).map_err(|e| fault(format!("scratch directory: {e}")))?;
    Ok(dir)
}

/// The directory a design is built into across calls, its own by its path,
/// kept so that the runs kept on disk beside what they wrote answer a later
/// call of the same content (cad-core-001 ruling 5), and the lock a build in
/// it holds.
fn kept_dir(path: &Path) -> PathBuf {
    let key = cad_board::api::core::Hash::of(path.to_string_lossy().as_bytes());
    std::env::temp_dir()
        .join("cad-mcp-builds")
        .join(key.hex().get(..16).unwrap_or("design"))
}

/// One build at a time in a design's kept directory.
static KEPT: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The design at `path` built: into its kept directory with the disk cache
/// on where the server keeps, else into a scratch directory, removed after.
fn build_kept(
    kernel: &dyn cad_engine::api::build::Kernel,
    path: &Path,
    kept: bool,
) -> Result<cad_engine::api::outcome::Outcome, McpError> {
    if kept {
        let _one = KEPT
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        return Ok(cad_engine::api::build::build_file_kept(
            path,
            kernel,
            &kept_dir(path),
        ));
    }
    let dir = scratch()?;
    let o = cad_engine::api::build::build_file_with(path, kernel, &dir);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(o)
}

fn lexicon() -> Result<Lexicon, McpError> {
    Lexicon::base().map_err(|e| fault(format!("lexicon: {e:?}")))
}

#[tool_router]
impl CadServer {
    #[tool(
        description = "How to conduct a design from a brief, in conversation with a designer, and which build of this server is running and how it stands: the whole of the server's instructions, the same text a client is sent on connecting (a conversation that reaches the server over a link is not sent them), the build at its head and, on the line after it, whether the running server is current, a newer build is on disk, it is behind its source, or that it cannot tell and why; then the project's domains, each file under domains/ whose product line is `:kind domain`, by name and file, the latest version of each marked; before any path has fixed the project, those of the repository the server was built from, which it names. Takes nothing."
    )]
    async fn conduct(&self) -> Result<String, McpError> {
        let standing = tokio::task::spawn_blocking(standing_now)
            .await
            .map_err(|e| fault(format!("conduct task: {e}")))?;
        let (root, heading) = self.paths.listed();
        Ok(format!(
            "{}\n\n{}",
            conducted(&standing),
            domains_in(&root, &heading, &lexicon()?)
        ))
    }

    #[tool(
        description = "Before your first use of a brief in a conversation, call `conduct` and follow it. A domain (`define <name> :kind domain`, a file under domains/, its version in its name, `<name>_v<n>.cad`): the template for a kind of product, which a design is made from and names (`:domain`). Answered with its nouns, under `nouns`: its report as `check` gives it (its modules and what each provides, its tree with each interface's offer, face, movement and what crosses it, its measures and limits, its clicks, its states, its requirements and the figures each design gives), then what each statement rests on; and the designs made from it in the project, under `designs`: each brief whose own product line names this domain or another version of it beside it, by its root's name and file, the version it names, where it stands, and its counts beside that version (left out, its own, the paths that depart), a statement resting on another design's own part of the V&S said under it; two designs of one root name are both listed and said to be ambiguous, neither chosen; a design naming an older version of the domain than the latest is marked, with the latest. Asked of a version that is not the latest, also under `later` a line saying a later version is beside it. Asked start (a new design's name; refused, naming the design and its file, where a design of this domain already has that name), also under `start` the text of a new design: every statement of the domain under the new root, each `?` kept, :rests-on carried, its product line naming the domain, and the file to write it to (briefs/<name>.cad); the server never writes it. The server holds no current domain: each call names its file. Runs no kernel."
    )]
    async fn domain(&self, Parameters(args): Parameters<DomainArgs>) -> Result<String, McpError> {
        let path = self.paths.resolve(&args.path)?;
        let src = read_source(&path)?;
        let lexicon = lexicon()?;
        let report = check_source(&src, &lexicon);
        let vs = self.vision_and_scope(&report, &path);
        let said = nouns(&report, vs.as_deref())
            .map_err(|refused| invalid(format!("{}: {refused}", args.path)))?;
        let name = report
            .concept()
            .and_then(|c| c.nodes().first().map(|(n, _)| (*n).to_owned()))
            .unwrap_or_default();
        let root = project_root(&path)
            .or_else(|| path.parent().map(Path::to_path_buf))
            .unwrap_or_default();
        let from_root = |p: &Path| from_root(p, &root);
        let found = designs_made_from(&path, &root, &lexicon);
        let each: Vec<(
            &str,
            &cad_vocab::api::check::Report,
            Option<&cad_vocab::api::check::Report>,
        )> = found
            .iter()
            .map(|(f, r, d)| (f.as_str(), r, d.as_ref()))
            .collect();
        // the files beside the domain: a later version of it among them
        // (cad-core-085; rulings on cad-core-081, open question 1)
        let beside: Vec<String> = path
            .parent()
            .and_then(|d| std::fs::read_dir(d).ok())
            .map(|es| {
                es.flatten()
                    .filter_map(|e| e.file_name().into_string().ok())
                    .collect()
            })
            .unwrap_or_default();
        let mut answer = serde_json::json!({
            "domain": name,
            "file": from_root(&path),
            "nouns": said,
            "designs": designs_of(&each, &beside),
        });
        if let (Some(later), Some(o)) = (
            later_version(&from_root(&path), &beside),
            answer.as_object_mut(),
        ) {
            o.insert(
                "later".to_owned(),
                serde_json::json!(format!(
                    "a later version of this domain is beside it: {later}"
                )),
            );
        }
        if let Some(start) = &args.start {
            // a name a design of this domain already has is refused, naming
            // the design and its file (rulings on cad-core-081, open
            // question 2): two of one name are the ambiguity listed above
            let taken: Vec<&str> = each
                .iter()
                .filter(|(_, r, _)| {
                    r.concept()
                        .and_then(|c| c.nodes().first().map(|(n, _)| *n))
                        .is_some_and(|n| n == start.as_str())
                })
                .map(|(f, ..)| *f)
                .collect();
            if !taken.is_empty() {
                return Err(invalid(format!(
                    "start {start}: refused\n  `{start}` is a design of this domain already: {}\n",
                    and_list(&taken)
                )));
            }
            // paths as the design would write them, from briefs/
            let from_briefs = |p: &Path| format!("../{}", from_root(p));
            let vs_file = report
                .concept()
                .and_then(|c| c.vision_and_scope())
                .map(|v| from_briefs(&path.parent().unwrap_or_else(|| Path::new(".")).join(v)));
            let text = started(&report, start, &from_briefs(&path), vs_file.as_deref())
                .map_err(|refused| invalid(format!("start {start}: {refused}")))?;
            if let Some(o) = answer.as_object_mut() {
                o.insert(
                    "start".to_owned(),
                    serde_json::json!({ "file": format!("briefs/{start}.cad"), "text": text }),
                );
            }
        }
        Ok(text(&answer))
    }

    #[tool(
        description = "The words of the language, each with signature, gloss and example. Optional domain: one pack of sketch, feature, datum, reference, interface, assembly, drawing or library. Optional path: a .cad file whose own definitions are served as well, under the file's name as their pack, and the definitions of each library it brings in (`library \"shop.cad\"`) under the library's name."
    )]
    async fn vocabulary(
        &self,
        Parameters(args): Parameters<VocabularyArgs>,
    ) -> Result<String, McpError> {
        let lexicon = lexicon()?;
        let mut words = lexicon.vocabulary(args.domain.as_deref());
        if let Some(path) = &args.path {
            let path = self.paths.resolve(path)?;
            let src = read_source(&path)?;
            let pack = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            let report = check_design(
                &src,
                &lexicon,
                path.parent().unwrap_or_else(|| Path::new(".")),
            );
            words.extend(
                report
                    .vocabulary(&pack)
                    .into_iter()
                    .filter(|w| args.domain.as_deref().is_none_or(|d| w.domain == d)),
            );
        }
        Ok(text(&answer::vocabulary(&words)))
    }

    #[tool(
        description = "Before your first use of a brief in a conversation, call `conduct` and follow it. Check a .cad file: diagnostics with line and column (each hole in the design, a `?` or a `tbd`, as an info diagnostic at its span, code Q0001), the queries list, and the degrees of freedom of each sketch. Optional profile: the kernel profile a part's board predicts on (occt, the default, or unseamed), and then each feature's predicted counts. An assembly's mates are checked against the interfaces its parts' own files (beside it) declare: the fit and the DoF ledger (a mate closing a loop is verified once the parts are built). A brief standing by itself (`define <product> :kind product` …) is answered with its report under `brief`, as scripts/check-brief.sh prints it: the tree, the connections, where the design stands, the boxes and verdicts for each state and alternative, and the open questions; a limit not met is in the report, not an error. A brief that checks has its sheets named under `brief_sheets`, one per state and alternative (the names scripts/check-brief.sh --sheets gives its files); render draws the one named. The V&S the brief's product names (`:vision-and-scope`) is read from beside the brief, and each section a statement rests on that it does not have is an open question. Asked rests_on (a section, or `nothing`) or chosen, a brief is answered with that list alone, as scripts/check-brief.sh --rests-on and --chosen print it; so is a drawn design that brings its brief in (`brief \"…\"`, its paths realised by `realise`), and asked a section it adds what is drawn under it (each realise line whose path rests on it, its own line or one above it), the part files those instances are made from, and the designs to rebuild. Asked against (the path of another version of the V&S the brief names), a brief or a drawn design that brings one in is answered with the delta alone, as scripts/check-brief.sh --against prints it: one line for each section (its number and heading, how it reads: differently, gone, new or the same, how many statements rest on it and, of a design, how many are drawn under it); a section's statements are asked for with rests_on. With in_full, the whole: the sections that read differently, each with the statements resting on it (and, of a design, what is drawn under it, the part files and the designs to rebuild), the sections gone with the statements left resting on nothing that exists, the sections new, and how many read the same. A domain (`define <name> :kind domain`) is reported as a domain: its tree, clicks and structural verdicts, each `?` each design's to give, no boxes; `domain` gives its nouns and its designs. A design made from a domain (`:domain`, read from beside it) is reported beside it: how many of its kinds are here, those left out, its own, where it departs, its limits and requirements compared, and, where a later version of the domain is beside it, one line saying so. Asked against the path of another version of its domain (a .cad file), a design is answered with the domain's delta: each statement that reads differently, is gone or is new, with the design's statements at that path. Runs no kernel."
    )]
    async fn check(&self, Parameters(args): Parameters<CheckArgs>) -> Result<String, McpError> {
        let path = self.paths.resolve(&args.path)?;
        let src = read_source(&path)?;
        // the delta against another version of the V&S (cad-core-061): the list alone
        if let Some(given) = &args.against {
            if args.rests_on.is_some() || args.chosen.unwrap_or(false) {
                return Err(invalid(
                    "one asking at a time: against, rests_on or chosen".to_owned(),
                ));
            }
            let in_full = args.in_full.unwrap_or(false);
            let other = self.paths.resolve(given)?;
            let against_text = read_source(&other)?;
            let brief = {
                let report = check_source(&src, &lexicon()?);
                // a domain's change (cad-core-080): another version of the
                // domain the design names, a `.cad` file
                if report.concept().is_some() && other.extension().is_some_and(|e| e == "cad") {
                    let named = self.domain_of(&report, &path)?;
                    let list = answer::domain_delta_of(
                        &report,
                        named.as_ref(),
                        &check_source(&against_text, &lexicon()?),
                        &other.display().to_string(),
                    );
                    return Ok(text(&serde_json::json!({ "list": list })));
                }
                report.concept().is_some().then(|| {
                    let named = self.vision_and_scope(&report, &path);
                    answer::brief_delta(
                        &report,
                        named.as_deref(),
                        &against_text,
                        &other.display().to_string(),
                        in_full,
                    )
                })
            };
            if let Some(list) = brief {
                return Ok(text(&serde_json::json!({ "list": list })));
            }
            if !src.lines().any(|l| l.trim_start().starts_with("brief \"")) {
                return Err(invalid(format!(
                    "{} is no brief: against is asked of a brief, or of a design that brings one in",
                    args.path
                )));
            }
            let at = path.clone();
            let list = tokio::task::spawn_blocking(move || brief_delta(&at, &other, in_full))
                .await
                .map_err(|e| fault(format!("check task: {e}")))?
                .unwrap_or_else(|refused| refused);
            return Ok(text(&serde_json::json!({ "list": list })));
        }
        // what a brief's statements rest on, asked: the list alone (cad-core-056)
        let asking = match (args.rests_on, args.chosen.unwrap_or(false)) {
            (None, false) => None,
            (Some(s), false) if s == "nothing" => Some(Asking::Nothing),
            (Some(s), false) => Some(Asking::RestsOn(s)),
            (None, true) => Some(Asking::Chosen),
            (Some(_), true) => {
                return Err(invalid(
                    "one asking at a time: rests_on or chosen".to_owned(),
                ));
            }
        };
        if let Some(asking) = asking {
            let brief = {
                let lexicon = lexicon()?;
                let report = check_source(&src, &lexicon);
                // asked of a domain, the designs made from it in the
                // project: those whose own part the section is are named
                // (cad-core-085; rulings on cad-core-081, open question 4)
                let found = if nouns(&report, None).is_ok() {
                    let root = project_root(&path)
                        .or_else(|| path.parent().map(Path::to_path_buf))
                        .unwrap_or_default();
                    designs_made_from(&path, &root, &lexicon)
                } else {
                    Vec::new()
                };
                let designs: Vec<(&str, &cad_vocab::api::check::Report)> =
                    found.iter().map(|(f, r, _)| (f.as_str(), r)).collect();
                report.concept().is_some().then(|| {
                    listed_with_designs(&report, &asking, &designs)
                        .unwrap_or_else(|refused| refused)
                })
            };
            if let Some(list) = brief {
                return Ok(text(&serde_json::json!({ "list": list })));
            }
            // a drawn design that brings its brief in (cad-core-058): the
            // brief's list, then what is drawn under the section, the part
            // files and the designs to rebuild, as the command prints it
            if !src.lines().any(|l| l.trim_start().starts_with("brief \"")) {
                return Err(invalid(format!(
                    "{} is no brief: rests_on and chosen are asked of a brief, or of a design that brings one in",
                    args.path
                )));
            }
            let at = path.clone();
            let list = tokio::task::spawn_blocking(move || brief_list(&at, &asking))
                .await
                .map_err(|e| fault(format!("check task: {e}")))?
                .unwrap_or_else(|refused| refused);
            return Ok(text(&serde_json::json!({ "list": list })));
        }
        let asked = match args.profile.as_deref() {
            None => None,
            Some("occt") => Some(KernelProfile::Occt),
            Some("unseamed") => Some(KernelProfile::Unseamed),
            Some(other) => {
                return Err(invalid(format!(
                    "no kernel profile `{other}`: occt or unseamed"
                )));
            }
        };
        // an assembly is checked against what its parts' own files declare
        let report = check_design_on(
            asked.unwrap_or(KernelProfile::Occt),
            &src,
            &lexicon()?,
            path.parent().unwrap_or_else(|| Path::new(".")),
        );
        let answer = answer::on_brief(
            answer::check(
                report.problems(),
                report.queries(),
                report.board(),
                report.errored(),
                report.unpredicted(),
            ),
            &report,
            self.vision_and_scope(&report, &path).as_deref(),
            self.domain_of(&report, &path)?.as_ref(),
            self.later_of(&report, &path).as_deref(),
        );
        Ok(text(&match asked {
            Some(profile) => answer::on_profile(answer, profile, &report),
            None => answer,
        }))
    }

    #[tool(
        description = "Before your first use of a brief in a conversation, call `conduct` and follow it. Build a .cad file in the headless kernel: per-feature facts, volume, bounding box, unpredicted count (features with neither a prediction nor a kernel fact) and the settled list (features the kernel settled), kernel version, and the words legal at the end. An assembly (a file that names parts made in files of their own, beside it, and places instances) builds each part as its own design first; its answer carries each instance with its link's facts (placed by hand, or by the mate solver from the grounded instance outward), and the assembly's instance count, volume, mates (each with its state and, for a journal in a bore, its ISO 286 fit), DoF ledger (mobility after every mate, each instance's freedoms left), interference (clear by bounds where the boxes are apart, else the kernel's common volume) and the bill of materials it records with `bom`; a part file that names parts is a sub-assembly, built as an assembly of its own and brought in as one unit. A design with choice points (`5 mm :or 3 mm`) is rehearsed: its answer carries the choices (each with its alternatives, the one chosen and what refuted the others), every fork played with its facts, and the rehearsal_budget as used/limit (CAD_REHEARSAL_BUDGET, default 50); on every build the kernel_budget as used/limit (default 200; a design of variants spends it per variant, kernel_calls_design its total) and the shared and repeated rounds answered from an earlier run of the same content. A design that brings its brief in carries `brief`, each statement's verdict and each realised instance's (inside its box at its place) in each state, met, not met by how much and where, or not yet testable and why, a verdict not met making the status breached; and `realised`, each state's frame (brief = drawn + frame), the alternatives drawn, the paths not drawn and the instances answering to no path."
    )]
    async fn build(&self, Parameters(args): Parameters<PathArgs>) -> Result<String, McpError> {
        let path = self.paths.resolve(&args.path)?;
        read_source(&path)?;
        // from its file: the parts an assembly names are read beside it
        let kernel = self.kernel.0.clone();
        let kept = self.kept;
        let outcome = tokio::task::spawn_blocking(move || build_kept(&*kernel, &path, kept))
            .await
            .map_err(|e| fault(format!("build task: {e}")))??;
        Ok(text(&answer::build(&outcome)))
    }

    #[tool(
        description = "The design's outline, built in the headless kernel: its taxonomy as one tree (assembly, instances, parts, features, sketches, down to the sketch elements; interfaces, mates and the drawing's nodes at their levels), every node with its scope path, kind, phase (predicted or settled), standing (Resolved, Ambiguous, Lost or Pending, for a node that resolves) and the facts the kernel returned; a part made in a file of its own holds that file's own tree, and a part held a second time points at the first (`same`). As JSON (`outline`) and as text (`text`), from the path `at` if given. With `element` (`feature:Element`), `located` is that kernel element's path. A tree that cannot be printed unambiguously (two nodes at one path) is refused, naming the path. The first call on any design."
    )]
    async fn outline(&self, Parameters(args): Parameters<OutlineArgs>) -> Result<String, McpError> {
        let path = self.paths.resolve(&args.path)?;
        read_source(&path)?;
        let design = path
            .file_stem()
            .map_or_else(|| "design".to_owned(), |s| s.to_string_lossy().into_owned());
        let kernel = self.kernel.0.clone();
        let kept = self.kept;
        let outcome = tokio::task::spawn_blocking(move || build_kept(&*kernel, &path, kept))
            .await
            .map_err(|e| fault(format!("build task: {e}")))??;
        let answer = answer::outline(
            &outcome,
            &design,
            args.at.as_deref().unwrap_or(""),
            args.element.as_deref(),
        );
        Ok(text(&answer?))
    }

    #[tool(
        description = "The interfaces a .cad file's part offers, built in the headless kernel: each with its kind, nominal, fit class, the reference it resolves through, and its resolution (Resolved, Ambiguous or Lost, and whether the topology is of its kind and size). For an assembly, its parts too, each with the interfaces it brought and their geometry in the part's frame (a tbd part, its envelope)."
    )]
    async fn interfaces(&self, Parameters(args): Parameters<PathArgs>) -> Result<String, McpError> {
        let path = self.paths.resolve(&args.path)?;
        read_source(&path)?;
        let kernel = self.kernel.0.clone();
        let kept = self.kept;
        let outcome = tokio::task::spawn_blocking(move || build_kept(&*kernel, &path, kept))
            .await
            .map_err(|e| fault(format!("build task: {e}")))??;
        Ok(text(&answer::interfaces(&outcome)))
    }

    #[tool(
        description = "The words the board allows at a point of a .cad file's history. Cursor: a sketch or feature label, start, or end (default)."
    )]
    async fn legal_moves(
        &self,
        Parameters(args): Parameters<LegalMovesArgs>,
    ) -> Result<String, McpError> {
        let src = read_source(&self.paths.resolve(&args.path)?)?;
        let report = check_source(&src, &lexicon()?);
        let board = &report.board();
        let label = args.cursor.as_deref().unwrap_or("end");
        let hole = report.queries().iter().find(|q| q.node == label);
        let end = board.cursors().last().unwrap_or_else(|| board.start());
        let at: Cursor = match label {
            "start" => board.start(),
            "end" => end,
            name => match (board.cursor_after(name), hole) {
                (Some(at), _) => at,
                // a tbd part is no node of the history: the end is where it is filled
                (None, Some(_)) => end,
                (None, None) => {
                    return Err(invalid(format!("no sketch or feature named {name}")));
                }
            },
        };
        Ok(text(&answer::legal_moves(board, at, label, hole)))
    }

    #[tool(
        description = "Build a .cad file and write the design out: format step, stl or fcstd writes the finished part (headless), dxf a sheet (headless), svg or pdf a sheet (the GUI's renderer, its balloons' fill read back), the one sheet or the one named by sheet; to is the file to write. Returns the build's status and the export's facts: what was written, by which executor, how many bytes."
    )]
    async fn export(&self, Parameters(args): Parameters<ExportArgs>) -> Result<String, McpError> {
        let path = self.paths.resolve(&args.path)?;
        read_source(&path)?;
        let to = self.paths.resolve(&args.to)?;
        // in any case: the Mac's file names take no notice of it (cad-core-053)
        if to
            .file_name()
            .is_some_and(|n| n.to_string_lossy().to_ascii_lowercase().ends_with(".cad"))
        {
            return Err(invalid(format!(
                "export refuses {}: the tools never write .cad source",
                to.display()
            )));
        }
        let dir = scratch()?;
        let run_in = dir.clone();
        let file = format!("design.{}", args.format);
        let (format, written, sheet) = (args.format.clone(), file.clone(), args.sheet);
        let kernel = self.kernel.0.clone();
        let outcome = tokio::task::spawn_blocking(move || {
            cad_engine::api::build::export(
                &path,
                &*kernel,
                &run_in,
                sheet.as_deref(),
                &[(&format, &written)],
            )
        })
        .await
        .map_err(|e| fault(format!("export task: {e}")))?;
        if outcome.status() != cad_engine::api::outcome::Status::Failed {
            std::fs::copy(dir.join(&file), &to)
                .map_err(|e| fault(format!("cannot write {}: {e}", to.display())))?;
        }
        let answer = text(&answer::export(&outcome, &to.to_string_lossy()));
        let _ = std::fs::remove_dir_all(Path::new(&dir));
        Ok(answer)
    }

    #[tool(
        description = "Before your first use of a brief in a conversation, call `conduct` and follow it. Build a .cad file and draw a sheet or a view as a PNG: a sheet by the GUI's renderer, a view by its own projection (hidden lines removed), headless. Returns the picture, and its facts: which executor drew it and which tool rasterised it. On a brief standing by itself, nothing is built: name is one of `brief_sheets` and the answer is that sheet's SVG as text, one sheet at a time: the boxes in three views (from above, the side and the end) at one scale, every box outlined and named, the envelope with its three sizes, a connection that does not close marked with its gap, a limit not met marked on the size it limits. A name the brief does not have is refused with the names it has."
    )]
    async fn render(
        &self,
        Parameters(args): Parameters<RenderArgs>,
    ) -> Result<CallToolResult, McpError> {
        let path = self.paths.resolve(&args.path)?;
        let src = read_source(&path)?;
        // a brief is drawn from itself, with no kernel (cad-core-052)
        if let Some(sheet) = answer::brief_sheet(&check_source(&src, &lexicon()?), &args.name) {
            let svg = sheet.map_err(invalid)?;
            return Ok(CallToolResult::success(vec![ContentBlock::text(svg)]));
        }
        let dir = scratch()?;
        let run_in = dir.clone();
        let png = dir.join("picture.png");
        let at = png.clone();
        let kernel = self.kernel.0.clone();
        let outcome = tokio::task::spawn_blocking(move || {
            cad_engine::api::build::render(&path, &*kernel, &run_in, &args.name, &at)
        })
        .await
        .map_err(|e| fault(format!("render task: {e}")))?;
        let mut content = vec![ContentBlock::text(text(&answer::render(&outcome)))];
        if outcome.rendered().is_some() {
            let bytes = std::fs::read(&png).map_err(|e| fault(format!("the picture: {e}")))?;
            content.push(ContentBlock::image(answer::base64(&bytes), "image/png"));
        }
        let _ = std::fs::remove_dir_all(Path::new(&dir));
        Ok(CallToolResult::success(content))
    }

    #[tool(
        description = "The bill of materials of an assembly .cad file, built in the headless kernel: the instances by part, an item each in the order of its first instance, with the part's name, its file (none for a tbd part), how many, made or tbd, and its volume each (a made part's, from its own build); a sub-assembly one item with its own bill nested one level. `recorded` says whether the file writes `bom`; one that does not is listed all the same."
    )]
    async fn bom(&self, Parameters(args): Parameters<PathArgs>) -> Result<String, McpError> {
        let path = self.paths.resolve(&args.path)?;
        read_source(&path)?;
        let kernel = self.kernel.0.clone();
        let kept = self.kept;
        let outcome = tokio::task::spawn_blocking(move || build_kept(&*kernel, &path, kept))
            .await
            .map_err(|e| fault(format!("build task: {e}")))??;
        Ok(text(&answer::bom(&outcome)))
    }

    #[tool(
        description = "What a STEP file holds, read by cad-inspect (the kernel-neutral reader; no kernel runs): each body by its name, with its content hash (BLAKE3 over its faces' identities, the same however a kernel numbers or orders them: what `import \"<file>\" :as <body> :hash \"<hash>\"` pins), its topology counts and genus, its faces by kind with their parameters and identities, its bounding box, and its volume, or why it is unmeasured. A query: it writes nothing."
    )]
    async fn inspect(&self, Parameters(args): Parameters<PathArgs>) -> Result<String, McpError> {
        let path = self.paths.resolve(&args.path)?;
        let src = read_source(&path)?;
        Ok(text(&answer::inspect(&args.path, &src)))
    }

    #[tool(
        description = "The holes in a .cad file (Law 12): each `?` and `tbd`, with the node that holds it, what is missing, the kind of value that fills it and the words that would, and the later steps and interfaces that wait on it. Runs no kernel."
    )]
    async fn queries(&self, Parameters(args): Parameters<PathArgs>) -> Result<String, McpError> {
        let src = read_source(&self.paths.resolve(&args.path)?)?;
        let report = check_source(&src, &lexicon()?);
        Ok(text(&answer::queries(report.queries())))
    }
}

/// Each `.cad` file under the project root, in no order: hidden directories
/// and `target/` left out (cad-core-081). Reads; writes nothing.
fn cad_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            match e.file_type() {
                Ok(t) if t.is_dir() => {
                    if name != "target" {
                        stack.push(p);
                    }
                }
                Ok(t) if t.is_file() && name.ends_with(".cad") => out.push(p),
                Ok(_) | Err(_) => {}
            }
        }
    }
    out
}

/// The project's domains, as `conduct` lists them (cad-core-081; receipt
/// cad-core-078, answer 7): under `heading`, which says whose they are
/// (cad-core-089), each `.cad` file under `domains/` whose product line is
/// `:kind domain`, by its name and its file from the project root, in the
/// order of their names and versions, the latest version of each marked. A
/// domain refused is listed and said to be so.
fn domains_in(root: &Path, heading: &str, lexicon: &Lexicon) -> String {
    // each: its family, its version, its name, its file, and whether refused
    let mut found: Vec<(String, u64, String, String, bool)> = Vec::new();
    let dir = root.join("domains");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map(|es| {
            es.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "cad"))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let report = check_source(&text, lexicon);
        let (name, refused) = match nouns(&report, None) {
            Ok(_) => (
                report
                    .concept()
                    .and_then(|c| c.nodes().first().map(|(n, _)| (*n).to_owned()))
                    .unwrap_or_default(),
                false,
            ),
            // refused: its product line, as written, says whether it is one
            Err(_) => match text
                .lines()
                .map(str::split_whitespace)
                .find_map(|mut w| (w.next() == Some("define")).then(|| w.collect::<Vec<_>>()))
            {
                Some(w) if w.windows(2).any(|p| p == [":kind", "domain"]) => {
                    (w.first().copied().unwrap_or_default().to_owned(), true)
                }
                Some(_) | None => continue,
            },
        };
        let file_name = file
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default();
        let version = file_name
            .strip_suffix(".cad")
            .and_then(|n| n.rsplit_once("_v"))
            .and_then(|(_, n)| n.parse::<u64>().ok())
            .unwrap_or(0);
        found.push((
            family(&file).unwrap_or_default(),
            version,
            name,
            format!("domains/{file_name}"),
            refused,
        ));
    }
    found.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    let mut out = format!("{heading}\n");
    if found.is_empty() {
        out.push_str("  none: no file under domains/ says `:kind domain`\n");
    }
    for (i, (fam, _, name, file, refused)) in found.iter().enumerate() {
        let latest = found.get(i.saturating_add(1)).is_none_or(|n| n.0 != *fam);
        out.push_str(&format!(
            "  {name}  {file}{}{}\n",
            if latest { ", the latest" } else { "" },
            if *refused {
                ", refused: check it by itself"
            } else {
                ""
            }
        ));
    }
    out
}

/// A domain's file's family: its name less its version (`kit_v2.cad` →
/// `kit`), or its whole name where it carries none.
fn family(file: &Path) -> Option<String> {
    let name = file.file_name()?.to_str()?.strip_suffix(".cad")?;
    Some(match name.rsplit_once("_v") {
        Some((stem, n)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => {
            stem.to_owned()
        }
        Some(_) | None => name.to_owned(),
    })
}

/// Whether a design's named domain (`named`, the path it gives, from its
/// file) is the domain at `domain` or a version of it beside it: the same
/// directory and the same name less its version (ruled on cad-core-078: a
/// new version beside the old, its version in its name).
fn one_domain(named: &Path, domain: &Path) -> bool {
    let dir = |p: &Path| p.parent().and_then(normalised);
    dir(named).is_some_and(|d| Some(d) == dir(domain))
        && family(named).is_some_and(|f| Some(f) == family(domain))
}

/// `p` by its path from the project root `root`, as the tools name files;
/// as given where it lies outside.
fn from_root(p: &Path, root: &Path) -> String {
    let (p, r) = (
        normalised(p).unwrap_or_else(|| p.to_path_buf()),
        normalised(root).unwrap_or_else(|| root.to_path_buf()),
    );
    p.strip_prefix(&r)
        .map_or_else(|_| p.display().to_string(), |q| q.display().to_string())
}

/// The designs made from the domain at `domain` in the project at `root`
/// (cad-core-081): each brief whose own product line names this domain, or
/// a version of it beside it, by its file from the root, checked, with the
/// version it names, checked, where read; in the order of their files.
fn designs_made_from(
    domain: &Path,
    root: &Path,
    lexicon: &Lexicon,
) -> Vec<(
    String,
    cad_vocab::api::check::Report,
    Option<cad_vocab::api::check::Report>,
)> {
    let mut found = Vec::new();
    for file in cad_files(root) {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        if !text.contains(":domain") {
            continue;
        }
        let design = check_source(&text, lexicon);
        let Some(named) = design.concept().and_then(|c| c.domain()) else {
            continue;
        };
        let at = file.parent().unwrap_or_else(|| Path::new(".")).join(named);
        if !one_domain(&at, domain) {
            continue;
        }
        let theirs = normalised(&at)
            .and_then(|a| std::fs::read_to_string(a).ok())
            .map(|t| check_source(&t, lexicon));
        found.push((from_root(&file, root), design, theirs));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Names joined as a sentence says them: `a`, `a and b`, `a, b and c`.
fn and_list(all: &[&str]) -> String {
    match all.split_last() {
        None => String::new(),
        Some((last, [])) => (*last).to_owned(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// What a client is told on connecting: the tools.
const TOOLS: &str = "Tools over .cad source files, which they never write. Call vocabulary first to learn \
    the words and outline first on any design, then check, build, interfaces, bom, queries and legal_moves with a file path; inspect reads a STEP file; \
    domain gives a domain's nouns, the designs made from it and the text of a new one; \
    export writes the design to the file named by to, and render draws a sheet or a \
    view as a PNG, or one of a brief's sheets as SVG.";

/// Which build this server is (cad-core-062): the commit it was built from,
/// and whether the tracked tree was clean (`build.rs`).
const BUILD: &str = concat!(
    "Build: commit ",
    env!("CAD_MCP_COMMIT"),
    ", tree ",
    env!("CAD_MCP_TREE"),
    "."
);

/// When this server started: a build written to its file after this is
/// newer than the one running (cad-core-063).
static STARTED: std::sync::OnceLock<SystemTime> = std::sync::OnceLock::new();

/// How the running server stands against the file it was started from and
/// the source it was built from (cad-core-063), as `conduct` says it.
#[derive(Debug, PartialEq, Eq)]
enum Standing {
    /// The file it was started from has been written since it started.
    NewerOnDisk,
    /// A commit under `crates/` is later than the one it was built from and
    /// not an ancestor of it.
    Behind,
    Current,
    /// The repository or `git` is not to be found, or the build names no
    /// commit: no fault, and it stops nothing.
    CannotTell(String),
}

impl Standing {
    fn said(&self) -> String {
        match self {
            Standing::NewerOnDisk => "a newer build is on disk: quit and reopen the app".to_owned(),
            Standing::Behind => {
                "behind its source: rebuild, then quit and reopen the app".to_owned()
            }
            Standing::Current => "current".to_owned(),
            Standing::CannotTell(why) => format!("cannot tell: {why}"),
        }
    }
}

/// How the server stands, given its inputs: the file it was started from
/// and when it started, the `git` to read history with, the repository and
/// the commit it was built from. Reads; writes nothing.
fn standing(exe: &Path, started: SystemTime, git: &str, repo: &Path, built: &str) -> Standing {
    match std::fs::metadata(exe).and_then(|m| m.modified()) {
        Ok(written) if written > started => return Standing::NewerOnDisk,
        Ok(_) => {}
        Err(e) => {
            return Standing::CannotTell(format!(
                "the server's own file {} is not read: {e}",
                exe.display()
            ));
        }
    }
    if built == "unknown" {
        return Standing::CannotTell("the build names no commit".to_owned());
    }
    if repo.as_os_str().is_empty() {
        return Standing::CannotTell("the server was built outside a repository".to_owned());
    }
    if !repo.is_dir() {
        return Standing::CannotTell(format!("no repository at {}", repo.display()));
    }
    // the commits under crates/ reachable from the repository's head and
    // not from the build's commit: a read of the history, no lock taken
    let out = std::process::Command::new(git)
        .arg("-C")
        .arg(repo)
        .args(["rev-list", "-1", &format!("{built}..HEAD"), "--", "crates/"])
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdin(std::process::Stdio::null())
        .output();
    match out {
        Err(e) => Standing::CannotTell(format!("{git} is not to be found: {e}")),
        Ok(o) if !o.status.success() => {
            let said = String::from_utf8_lossy(&o.stderr);
            Standing::CannotTell(format!(
                "git, in {}: {}",
                repo.display(),
                said.lines().next().unwrap_or("no answer").trim()
            ))
        }
        Ok(o) if String::from_utf8_lossy(&o.stdout).trim().is_empty() => Standing::Current,
        Ok(_) => Standing::Behind,
    }
}

/// How this server stands now, as `conduct` says it.
fn standing_now() -> Standing {
    let started = *STARTED.get_or_init(SystemTime::now);
    match std::env::current_exe() {
        Ok(exe) => standing(
            &exe,
            started,
            "git",
            Path::new(env!("CAD_MCP_REPO")),
            env!("CAD_MCP_COMMIT"),
        ),
        Err(e) => Standing::CannotTell(format!("the server's own file is not found: {e}")),
    }
}

/// The server information's version: the crate's, then the commit and, where
/// the tree was not clean, why not (`0.2.0+1de0d6c3a9f1`,
/// `0.2.0+1de0d6c3a9f1.modified`).
fn build_version() -> String {
    let tree = match env!("CAD_MCP_TREE") {
        "clean" => String::new(),
        other => format!(".{other}"),
    };
    format!(
        "{}+{}{tree}",
        env!("CARGO_PKG_VERSION"),
        env!("CAD_MCP_COMMIT")
    )
}

/// What a client is sent on connecting, and what `conduct` answers: the
/// build, the tools, and how to design from a brief (one text, one source).
fn instructions() -> String {
    format!("{BUILD}\n\n{TOOLS}\n\n{DESIGNING}")
}

/// What `conduct` answers (cad-core-063): the instructions, with how the
/// running server stands said on the line under the build.
fn conducted(standing: &Standing) -> String {
    format!(
        "{BUILD}\nThe running server: {}.\n\n{TOOLS}\n\n{DESIGNING}",
        standing.said()
    )
}

/// And how to design from a brief (cad-core-053, the text as ruled; its
/// first-reading paragraph as ruled on cad-core-056-R1, cad-core-056-R2;
/// the paragraph on a V&S change after the numbered turns, ruling 2 on
/// cad-core-056-R2, replaced by cad-core-061's; the paragraph on domains,
/// cad-core-078's answer 7 brought up to the rulings since, cad-core-081;
/// the paragraph on the V&S, word for word as ruled, cad-core-085).
const DESIGNING: &str = r#"DESIGNING FROM A BRIEF, IN CONVERSATION WITH A DESIGNER

The product's own Vision & Scope (prose) is the bible. You never change a
figure in it. The designer rules; a ruling goes into its revision record,
and the brief follows.

This server checks a brief and draws it; it never writes the brief's file.
You edit the brief's file yourself, with your own file tools.

First reading. Given a V&S and no brief, write briefs/<product>.cad: the
product, naming its V&S (:vision-and-scope); its states; the capabilities
its intent needs, each a module that :provides one; under them its
assemblies and parts as boxes; its named connections; alternatives where a
private choice is open, and a connection :considered where an interface is.
Every statement but the product's says where it comes from: :rests-on
"<sections of the V&S>", or what it holds chosen (:chosen "<what and why>";
on choose, its :because), or both. A figure not known is `?`. Never a
figure without one of these. Then check the brief, show a sheet, and list
back what is open and what you chose.

Each turn after that:
1. Say the designer's intent back as the statements you will change.
2. Edit the brief. Check it.
3. Report what changed in the verdicts, in plain words, with the figures.
4. Show the sheet where the change is seen (render, by the sheet's name).
5. Say anything you chose that the designer did not say.

When the V&S changes, leave the brief naming the version it was written
to. Ask the check for the delta against the new version, and work
through every statement it lists with the designer: change it, or say
that it stands. Name the new version in the brief only when the list is
done.

Before a first reading or a delta, call `conduct` and read what it says
of the build. If it says a newer build is on disk, or that the server is
behind its source, say so and stop until the designer has done what it
says.

THE V&S. A product's V&S is the designer's document; never change a
figure in it. It is in three parts: the kind (what it is and must do,
then how it breaks down, interfaces first, with no figures); the
designs (each its mission, limits and sizes, what it adds and what it
leaves out, with what several designs choose alike said once between
the kind and the designs); and working material. The domain states the
need; a design chooses how to meet it: a proa needs a beam joining its
hulls, and that the beam folds is a design's choice. A domain does not
prescribe: a design may leave something out, be silent on it, or add
what it likes, and still be one of the kind. A statement rests on the
passage that holds the sentence it answers, on the kind for the need
and on the design for the choice, and may rest on both. Asked to
restructure a V&S, move whole paragraphs, add no word, make it a
version of its own, and show that nothing was lost.

DOMAINS. A domain is the template for a kind of product (a proa, a lathe,
an induction heater): its kinds of assembly and part, its modules and what
each provides, its interfaces and how they click, its states, its
measures, limits and requirements, with few figures or none. A design is
made from one and names it (:domain), and names its own sections of the
V&S on its product line (:rests-on). `conduct` lists the project's
domains. At the start, ask the designer which domain; call `domain` with
its file, and say back its designs by name and where each stands; open
one (check its brief) or start one: ask its name, call `domain` with
start, write what it gives to briefs/<name>.cad, then fill its figures
from the designer and from the design's own section of the V&S, never
from another design. Use the domain's names for things. A design may
leave out a kind, a limit or a requirement of its domain, add its own, or
depart from it: say so, it is not a fault. Do not edit the domain while
working on a design; a change the domain needs is put to the designer,
and made in a new version of it. When a later version of the domain is
beside a design, ask the check for the delta against it, and work
through it as for a V&S.

Where a V&S disagrees with itself, say where, and have it corrected
before any statement of the brief is moved.

A limit not met is a finding, not an error: report it and by how much. Do
not move a figure to make a limit met. Where the structure itself is
undecided, keep the alternatives side by side; choose one only when the
designer does, with the designer's reason. Use the designer's names for
things. Ask when a valid brief needs something only the designer knows."#;

impl CadServer {
    /// The text of the V&S a brief's product names (cad-core-056), read
    /// from beside the brief's file; `None` where it names none, or the file
    /// is not read or lies outside the project root (then reported as not
    /// found).
    fn vision_and_scope(
        &self,
        report: &cad_vocab::api::check::Report,
        brief: &Path,
    ) -> Option<String> {
        let named = report.concept()?.vision_and_scope()?;
        let at = brief.parent().unwrap_or_else(|| Path::new(".")).join(named);
        let file = self.paths.resolve(&at.to_string_lossy()).ok()?;
        std::fs::read_to_string(file).ok()
    }

    /// The domain a design's product names (cad-core-079), read from beside
    /// the brief's file as its V&S is and checked; `None` where it names
    /// none, or the file is not read or lies outside the project root (then
    /// the design is refused: its domain was not read).
    fn domain_of(
        &self,
        report: &cad_vocab::api::check::Report,
        brief: &Path,
    ) -> Result<Option<cad_vocab::api::check::Report>, McpError> {
        let Some(named) = report.concept().and_then(|c| c.domain()) else {
            return Ok(None);
        };
        let at = brief.parent().unwrap_or_else(|| Path::new(".")).join(named);
        let Some(text) = self
            .paths
            .resolve(&at.to_string_lossy())
            .ok()
            .and_then(|file| std::fs::read_to_string(file).ok())
        else {
            return Ok(None);
        };
        Ok(Some(check_source(&text, &lexicon()?)))
    }
}

impl CadServer {
    /// A later version of the domain a design names, beside that domain, as
    /// the design would name it (cad-core-080, cad-core-081): `None` where it
    /// names none, the domain is not found, or none is later.
    fn later_of(&self, report: &cad_vocab::api::check::Report, brief: &Path) -> Option<String> {
        let named = report.concept()?.domain()?;
        let at = brief.parent().unwrap_or_else(|| Path::new(".")).join(named);
        let file = self.paths.resolve(&at.to_string_lossy()).ok()?;
        let beside: Vec<String> = std::fs::read_dir(file.parent()?)
            .ok()?
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        later_version(named, &beside)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for CadServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(
                Implementation::new("cad-mcp", build_version()).with_description(BUILD),
            )
            .with_instructions(instructions())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)] // AGENTS rule 7: test code
mod tests {
    //! How the running server stands (cad-core-063), each answer made to
    //! happen with its inputs given: a scratch repository, never this one's
    //! history; a file standing for the server's own.

    use super::{Standing, conducted, standing};
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::{Duration, SystemTime};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cad-mcp-063-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn git(repo: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(repo)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    /// A commit writing `file`; its id, 12 characters as the build names it.
    fn commit(repo: &Path, file: &str) -> String {
        let at = repo.join(file);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        let n = std::fs::read_dir(repo).map(Iterator::count).unwrap_or(0);
        std::fs::write(&at, format!("{file} {n} {:?}\n", SystemTime::now())).unwrap();
        git(repo, &["add", "--", file]);
        git(repo, &["commit", "-q", "-m", file]);
        git(repo, &["rev-parse", "--short=12", "HEAD"])
    }

    /// A file standing for the server's own, and a start before and after it was written.
    fn exe(dir: &Path) -> (PathBuf, SystemTime, SystemTime) {
        let exe = dir.join("cad-mcp");
        std::fs::write(&exe, b"a build").unwrap();
        let written = std::fs::metadata(&exe).unwrap().modified().unwrap();
        let second = Duration::from_secs(1);
        (exe, written - second, written + second)
    }

    #[test]
    fn a_build_written_since_the_server_started_is_newer_on_disk() {
        let dir = scratch("newer");
        let (exe, before, after) = exe(&dir);
        // the repository is not looked at once a newer build is on disk
        assert_eq!(
            standing(&exe, before, "git", &dir.join("none"), "0123456789ab"),
            Standing::NewerOnDisk
        );
        assert_ne!(
            standing(&exe, after, "git", &dir.join("none"), "0123456789ab"),
            Standing::NewerOnDisk
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_a_later_commit_under_crates_leaves_it_behind() {
        let dir = scratch("behind");
        let repo = dir.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q"]);
        let (exe, _, after) = exe(&dir);
        let built = commit(&repo, "crates/a/src/lib.rs");
        assert_eq!(
            standing(&exe, after, "git", &repo, &built),
            Standing::Current
        );
        // a receipt, a ruling: no commit under crates/
        commit(&repo, "receipts/inbox/r.md");
        commit(&repo, "docs/eop/d.md");
        assert_eq!(
            standing(&exe, after, "git", &repo, &built),
            Standing::Current
        );
        let later = commit(&repo, "crates/a/src/more.rs");
        assert_eq!(
            standing(&exe, after, "git", &repo, &built),
            Standing::Behind
        );
        // built from that commit, or from a later one touching nothing under crates/
        assert_eq!(
            standing(&exe, after, "git", &repo, &later),
            Standing::Current
        );
        let docs = commit(&repo, "docs/e.md");
        assert_eq!(
            standing(&exe, after, "git", &repo, &docs),
            Standing::Current
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn with_no_repository_or_no_git_it_cannot_tell_and_says_why() {
        let dir = scratch("cannot");
        let (exe, _, after) = exe(&dir);
        let plain = dir.join("plain");
        std::fs::create_dir_all(&plain).unwrap();
        for (git, repo, built) in [
            ("git", dir.join("gone"), "0123456789ab"),
            ("git", PathBuf::new(), "0123456789ab"),
            ("git", plain.clone(), "0123456789ab"),
            ("/nonexistent/git", plain.clone(), "0123456789ab"),
            ("git", plain.clone(), "unknown"),
        ] {
            let s = standing(&exe, after, git, &repo, built);
            let Standing::CannotTell(why) = &s else {
                panic!("{git} {} {built}: {s:?}", repo.display());
            };
            assert!(!why.is_empty(), "{s:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The four lines as a client sees them, on the line under the build.
    #[test]
    fn conduct_says_how_it_stands_under_the_build() {
        for (s, line) in [
            (
                Standing::NewerOnDisk,
                "The running server: a newer build is on disk: quit and reopen the app.",
            ),
            (
                Standing::Behind,
                "The running server: behind its source: rebuild, then quit and reopen the app.",
            ),
            (Standing::Current, "The running server: current."),
            (
                Standing::CannotTell("no repository at /x".to_owned()),
                "The running server: cannot tell: no repository at /x.",
            ),
        ] {
            let said = conducted(&s);
            let mut lines = said.lines();
            assert!(lines.next().unwrap().starts_with("Build: commit "));
            assert_eq!(lines.next(), Some(line));
            assert_eq!(lines.next(), Some(""));
        }
    }
}
