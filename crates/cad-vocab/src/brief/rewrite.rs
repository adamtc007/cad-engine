//! `:allows` rewritten as a joint's freedoms (cad-core-110; T9's
//! definition of done, the `:allows` refactor planned, part (a); the owner,
//! 2026-12-16 21:35, answers 2 and 4; rulings on cad-core-101, open
//! question 1). A front end to the printer: a flat brief that says
//! `:allows` is printed in the form that replaces it, by one rule; a brief
//! that says no `:allows` is printed as it is, byte for byte.
//!
//! The rule, a connection at a time (its group: the line that makes it,
//! its own lines and its carriers' lines):
//!
//! - **On a connection** (the line that makes it, a click's included): the
//!   line takes `:freedoms 1` (`2` for `turn-and-slide`) after its `:as`,
//!   loses `:allows` and its `:about`, and a freedom is defined under it:
//!   `turn` about, `travel` along, the direction of the part moved against
//!   (the part the connection goes to), the world's x, y and z its length,
//!   width and height.
//! - **With `:when`** (a line of its own): the line becomes the freedom's
//!   `define`, keeping its `:rests-on` and `:chosen`; in each other state
//!   of the same parent, not one it is let go in, the freedom is held
//!   (`require <freedom> :held :when <state>`).
//! - **Beside a `:turned` position line** (`:when` a state): the line
//!   becomes the freedom's value there, `require <freedom> :at <angle>`,
//!   `:held` too where the movement is not allowed in that state; its
//!   landing goes, the value saying where the part sits. A box turned a
//!   quarter reads the same either way round, a turn about where the joint
//!   lands does not: the sign taken is the one that puts every box where
//!   the old line put it, and where neither does, the use does not map.
//! - **On a joint carried by a part** (a carrier's line in that state): the
//!   carrier line keeps which part carries and `:when`, and loses its
//!   landing and turn, which become the value as above.
//! - **On an interface's side**: the side loses `:allows`, its kind being
//!   the cause; an `:about x`, `y` or `z` becomes its own part's length,
//!   width or height. A movement its kind does not give is the joint's
//!   intent to judge, not the side's.
//!
//! A use is rewritten only where the brief so rewritten checks with no new
//! refusal and every box, closure and limit's verdict in every state as
//! before; otherwise its group is left as written, listed with its line and
//! the reason. A movement the old form gave no limit is written with none.

use super::nested::as_written;
use crate::lexicon::Lexicon;
use crate::reader::{Token, TokenKind};
use std::collections::BTreeMap;

/// A brief with its `:allows` rewritten, and each use left as written,
/// with its line and why.
pub(super) struct Rewritten {
    pub(super) source: String,
    pub(super) left: Vec<String>,
}

/// One named value of a statement: its key, its values as written, and
/// where it runs on its line, the key's start to the last value's end
/// (characters, from nought).
#[derive(Clone, Debug)]
struct Item {
    key: String,
    values: Vec<String>,
    from: usize,
    to: usize,
}

/// One statement of a flat brief, by its line.
#[derive(Clone, Debug)]
struct Stmt {
    /// Its line, from nought.
    line: usize,
    verb: String,
    subject: String,
    items: Vec<Item>,
}

impl Stmt {
    fn get(&self, key: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.key == key)
    }

    fn value(&self, key: &str) -> Option<&str> {
        self.get(key)
            .and_then(|i| i.values.first())
            .map(String::as_str)
    }

    fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// `:rests-on` and `:chosen` as written, each with its key.
    fn sources(&self) -> String {
        let mut s = String::new();
        for k in ["rests-on", "chosen"] {
            if let Some(i) = self.get(k) {
                s.push_str(&format!(" :{k} {}", i.values.join(" ")));
            }
        }
        s
    }
}

/// The statements of a flat source, each with its named values.
fn statements(source: &str) -> Vec<Stmt> {
    let read = crate::reader::read(source);
    let text: Vec<&str> = source.lines().collect();
    let mut by: BTreeMap<u32, Vec<&Token>> = BTreeMap::new();
    for t in read.tokens() {
        by.entry(t.loc.line).or_default().push(t);
    }
    let mut out = Vec::new();
    for (line, toks) in by {
        let index = usize::try_from(line.saturating_sub(1)).unwrap_or(usize::MAX);
        let Some(written) = text.get(index) else {
            continue;
        };
        let words: Vec<&&Token> = toks
            .iter()
            .filter(|t| !matches!(t.kind, TokenKind::Comment(_)))
            .collect();
        let (Some(verb), Some(subject)) = (words.first(), words.get(1)) else {
            continue;
        };
        let mut items: Vec<Item> = Vec::new();
        for t in words.iter().skip(2) {
            let from = usize::try_from(t.loc.col.saturating_sub(1)).unwrap_or(0);
            let to = usize::try_from(t.loc.end_col.saturating_sub(1)).unwrap_or(0);
            match (&t.kind, items.last_mut()) {
                (TokenKind::Named(k), _) => items.push(Item {
                    key: k.clone(),
                    values: Vec::new(),
                    from,
                    to,
                }),
                (_, Some(i)) => {
                    i.values.push(as_written(written, t));
                    i.to = to;
                }
                (_, None) => {}
            }
        }
        out.push(Stmt {
            line: index,
            verb: as_written(written, verb),
            subject: as_written(written, subject),
            items,
        });
    }
    out
}

/// The world's axis as an extent of the part moved against, unturned.
fn extent(axis: &str) -> Option<&'static str> {
    match axis {
        "x" | "length" => Some("length"),
        "y" | "width" => Some("width"),
        "z" | "height" => Some("height"),
        _ => None,
    }
}

/// A line with spans of it replaced (characters, from nought, the end
/// not taken), every other character as written.
fn spliced(written: &str, spans: &[(usize, usize, String)]) -> String {
    let chars: Vec<char> = written.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    loop {
        // what is put in at a place first, then what is taken out from it
        for (_, _, put) in spans.iter().filter(|(from, to, _)| *from == i && *to == i) {
            out.push_str(put);
        }
        if let Some((_, to, put)) = spans.iter().find(|(from, to, _)| *from == i && *to > i) {
            out.push_str(put);
            i = *to;
            continue;
        }
        let Some(c) = chars.get(i) else { break };
        out.push(*c);
        i = i.saturating_add(1);
    }
    out
}

/// A named value's span with the blank before it, to take it out.
fn dropped(written: &str, item: &Item) -> (usize, usize, String) {
    let chars: Vec<char> = written.chars().collect();
    let mut from = item.from;
    while from > 0
        && chars
            .get(from.saturating_sub(1))
            .is_some_and(|c| c.is_whitespace())
    {
        from = from.saturating_sub(1);
    }
    (from, item.to, String::new())
}

/// The leading blank of a line, as written.
fn indent(written: &str) -> &str {
    let n = written.len().saturating_sub(written.trim_start().len());
    written.get(..n).unwrap_or("")
}

/// What one group's rewrite does to the source: each line replaced by the
/// lines given (none to remove it), by its line.
type Edits = BTreeMap<usize, Vec<String>>;

/// A state, by its path, and its parent's.
struct State {
    path: String,
    parent: String,
}

/// The state a `:when` names, by its last name or its path under the root.
fn state_named<'a>(states: &'a [State], product: &str, w: &str) -> Option<&'a State> {
    let full = format!("{product}.{w}");
    let found: Vec<&State> = states
        .iter()
        .filter(|s| s.path == full || s.path.rsplit('.').next() == Some(w))
        .collect();
    match found.as_slice() {
        [one] => Some(one),
        _ => found.into_iter().find(|s| s.path == full),
    }
}

/// What a connection's group maps to: the edits, and the `:turned` lines
/// whose sign the boxes decide.
struct Plan {
    /// The first use's line.
    at: usize,
    /// The edits with each `:turned` line's angle as said.
    edits: Edits,
    /// For each `:turned` line, by its line: the line as it reads with the
    /// angle the other way round, where that differs.
    flips: Vec<(usize, Vec<String>)>,
}

/// A use left as written: its line (from nought) and why.
type Left = (usize, String);

/// The plan for the connection `joint` (its path), or why it is left.
fn plan(
    joint: &str,
    stmts: &[Stmt],
    text: &[&str],
    states: &[State],
    product: &str,
) -> Result<Plan, Left> {
    let making = stmts
        .iter()
        .find(|s| {
            s.verb == "connect"
                && s.has("to")
                && s.value("as")
                    .is_some_and(|a| format!("{product}.{a}") == joint)
        })
        .ok_or((0, format!("`{joint}` is made by no line above")))?;
    let own: Vec<&Stmt> = stmts
        .iter()
        .filter(|s| s.verb == "connect" && s.subject == joint && !s.has("to"))
        .collect();
    let uses: Vec<&Stmt> = std::iter::once(making)
        .chain(own.iter().copied())
        .filter(|s| s.has("allows"))
        .collect();
    let Some(first) = uses.first() else {
        return Err((making.line, format!("`{joint}` says no `:allows`")));
    };
    let at = first.line;
    if making.has("freedoms") {
        return Err((
            at,
            format!("`{joint}` is a joint already: its freedoms are said under it"),
        ));
    }
    if making.has("allows") && making.has("when") {
        return Err((
            at,
            format!(
                "the line that makes `{joint}` is said `:when {}`: a joint is made in every state, and this one is made in that state only",
                making.value("when").unwrap_or("")
            ),
        ));
    }
    let movement = first.value("allows").unwrap_or("");
    let axis = first.value("about").unwrap_or("");
    if uses
        .iter()
        .any(|u| u.value("allows") != Some(movement) || u.value("about").unwrap_or("") != axis)
    {
        return Err((
            at,
            format!(
                "`{joint}` is said to move in two ways: which freedoms the joint leaves is the designer's to say"
            ),
        ));
    }
    if let Some(u) = uses.iter().find(|u| u.has("carried-by")) {
        return Err((
            u.line,
            "a carrier's line says a movement: not read".to_owned(),
        ));
    }
    let Some(dir) = extent(axis) else {
        return Err((
            at,
            format!("`:allows {movement}` says no axis: the freedom's direction is not said"),
        ));
    };
    // the part moved against: the part the connection goes to
    let against = making.value("to").unwrap_or("");
    // a quarter turn about another axis than the movement's changes which of
    // the part's extents the world's axis is; about the same axis, or a half
    // turn, it does not
    let crosses = |s: &Stmt| {
        let same = extent(s.value("about").unwrap_or("")) == extent(axis);
        let half = matches!(s.value("turned"), Some("0" | "180" | "-180" | "360"));
        !(same || half)
    };
    let turned_against = stmts.iter().any(|s| {
        s.verb == "connect" && s.has("turned") && crosses(s) && {
            let comes = if s.has("to") {
                Some(s.subject.as_str())
            } else if let Some(c) = s.value("carried-by") {
                Some(c)
            } else {
                stmts
                    .iter()
                    .find(|m| {
                        m.verb == "connect"
                            && m.has("to")
                            && m.value("as")
                                .is_some_and(|a| format!("{product}.{a}") == s.subject)
                    })
                    .map(|m| m.subject.as_str())
            };
            comes == Some(against)
        }
    });
    if turned_against {
        return Err((
            at,
            format!(
                "`{against}`, the part moved against, stands turned about another axis in a state: its length, width and height are not the world's x, y and z there"
            ),
        ));
    }
    let freedoms: Vec<(&str, &str)> = match movement {
        "turn" => vec![("turn", "about")],
        "slide" => vec![("travel", "along")],
        "turn-and-slide" => vec![("turn", "about"), ("travel", "along")],
        other => {
            return Err((
                at,
                format!("`:allows {other}` is no movement the rule maps"),
            ));
        }
    };
    // where it is allowed: every state, or those its uses name
    let every = uses.iter().any(|u| !u.has("when"));
    let mut allowed: Vec<&State> = Vec::new();
    for u in &uses {
        if let Some(w) = u.value("when") {
            let s = state_named(states, product, w)
                .ok_or((u.line, format!("`:when {w}` names no state found")))?;
            allowed.push(s);
        }
    }
    let released: Vec<&State> = own
        .iter()
        .filter(|s| s.has("released"))
        .filter_map(|s| s.value("when"))
        .filter_map(|w| state_named(states, product, w))
        .collect();
    // the lines that say where it is in a state: a turn, or a landing
    let mut values: Vec<(&Stmt, &State)> = Vec::new();
    for s in own.iter().copied() {
        if s.has("allows") || s.has("released") || s.has("considered") {
            continue;
        }
        let Some(w) = s.value("when") else { continue };
        let landing = ["on", "from", "at", "inside"].iter().any(|k| s.has(k));
        let st = state_named(states, product, w)
            .ok_or((s.line, format!("`:when {w}` names no state found")))?;
        if !s.has("turned") {
            if landing {
                return Err((
                    s.line,
                    format!(
                        "`{joint}` is placed in `{w}` by a landing of its own; a joint's place in a state comes from its freedom's value, and no turn or slide that puts it there is said"
                    ),
                ));
            }
            continue;
        }
        if movement == "slide" {
            return Err((
                s.line,
                format!("`{joint}` slides and is turned in `{w}`: no freedom of it turns"),
            ));
        }
        if extent(s.value("about").unwrap_or("")) != Some(dir) {
            return Err((
                s.line,
                format!(
                    "`{joint}` is turned in `{w}` about {} and moves about {axis}: the turn is no value of its freedom",
                    s.value("about").unwrap_or("no axis")
                ),
            ));
        }
        if s.line < at {
            return Err((
                s.line,
                format!("`{joint}` is turned in `{w}` above the line that says how it moves"),
            ));
        }
        values.push((s, st));
    }
    let siblings: Vec<&State> = if every {
        Vec::new()
    } else {
        states
            .iter()
            .filter(|s| allowed.iter().any(|a| a.parent == s.parent))
            .collect()
    };
    let mut edits: Edits = BTreeMap::new();
    let mut flips: Vec<(usize, Vec<String>)> = Vec::new();
    let line_of = |s: &Stmt| text.get(s.line).copied().unwrap_or("");
    // the line that makes it: `:freedoms`, and no `:allows` or its `:about`
    let count = freedoms.len();
    let as_item = making
        .get("as")
        .ok_or((making.line, "no `:as`".to_owned()))?;
    let mut spans: Vec<(usize, usize, String)> =
        vec![(as_item.to, as_item.to, format!(" :freedoms {count}"))];
    if making.has("allows") {
        spans.extend(
            making
                .items
                .iter()
                .filter(|i| i.key == "allows" || i.key == "about")
                .map(|i| dropped(line_of(making), i)),
        );
    }
    let made = spliced(line_of(making), &spans);
    // the freedoms, and where each is held
    let mut defined: Vec<String> = Vec::new();
    let pad = indent(line_of(first));
    let tail = if first.line == making.line {
        String::new()
    } else {
        first.sources()
    };
    for (name, how) in &freedoms {
        defined.push(format!(
            "{pad}define {joint}.{name} :kind freedom :{how} {dir}{tail}"
        ));
    }
    for s in &siblings {
        let said = allowed.iter().any(|a| a.path == s.path)
            || released.iter().any(|r| r.path == s.path)
            || values.iter().any(|(_, v)| v.path == s.path);
        if said {
            continue;
        }
        let w = s.path.rsplit('.').next().unwrap_or("");
        for (name, _) in &freedoms {
            defined.push(format!("{pad}require {joint}.{name} :held :when {w}"));
        }
    }
    if first.line == making.line {
        let mut v = vec![made];
        v.extend(defined);
        edits.insert(making.line, v);
    } else {
        edits.insert(making.line, vec![made]);
        edits.insert(first.line, defined);
    }
    for u in uses.iter().skip(1) {
        edits.insert(u.line, Vec::new());
    }
    // each `:turned` line: its value, and the carrier where it is a carrier's
    for (s, st) in values {
        let angle = s
            .get("turned")
            .map(|i| i.values.clone())
            .unwrap_or_default();
        let w = s.value("when").unwrap_or("");
        let held = if every || allowed.iter().any(|a| a.path == st.path) {
            ""
        } else {
            " :held"
        };
        let at_pad = indent(line_of(s));
        let figure = angle.join(" ");
        let other = match angle.first().map(String::as_str) {
            Some("?" | "0" | "180") | None => None,
            Some(n) => Some(match n.strip_prefix('-') {
                Some(pos) => format!("{pos} {}", angle.get(1).map_or("deg", String::as_str)),
                None => format!("-{n} {}", angle.get(1).map_or("deg", String::as_str)),
            }),
        };
        let make = |fig: &str| {
            let mut v = Vec::new();
            if let Some(c) = s.value("carried-by") {
                v.push(format!(
                    "{at_pad}connect {joint} :carried-by {c} :when {w}{}",
                    s.get("rests-on")
                        .map(|i| format!(" :rests-on {}", i.values.join(" ")))
                        .unwrap_or_default()
                ));
            }
            v.push(format!(
                "{at_pad}require {joint}.turn{held} :at {fig} :when {w}{}",
                s.sources()
            ));
            v
        };
        edits.insert(s.line, make(&figure));
        if let Some(o) = other {
            flips.push((s.line, make(&o)));
        }
    }
    Ok(Plan { at, edits, flips })
}

/// The side's edits: no `:allows`, its axis in its own part's extents.
fn side(s: &Stmt, written: &str) -> Vec<String> {
    let mut spans: Vec<(usize, usize, String)> = s
        .items
        .iter()
        .filter(|i| i.key == "allows")
        .map(|i| dropped(written, i))
        .collect();
    if let Some(a) = s.get("about")
        && let Some(axis) = a.values.first()
        && let Some(e) = extent(axis)
        && e != axis
    {
        spans.push((
            a.to.saturating_sub(axis.chars().count()),
            a.to,
            e.to_owned(),
        ));
    }
    vec![spliced(written, &spans)]
}

/// The source with the edits applied, line for line.
fn applied(text: &[&str], edits: &[&Edits], trailing_newline: bool) -> String {
    let mut out: Vec<String> = Vec::new();
    for (i, l) in text.iter().enumerate() {
        match edits.iter().find_map(|e| e.get(&i)) {
            Some(v) => out.extend(v.iter().cloned()),
            None => out.push((*l).to_owned()),
        }
    }
    let mut s = out.join("\n");
    if trailing_newline {
        s.push('\n');
    }
    s
}

/// Whether the rewritten brief lays out as the old one: it checks with no
/// refusal, and every box, closure and limit's verdict in every state is as
/// before; else the first that differs.
fn same_layout(was: &crate::check::Report, is: &crate::check::Report) -> Result<(), String> {
    if let Some(p) = is.problems().iter().find(|p| p.is_error()) {
        return Err(format!(
            "the line so rewritten is refused: {}",
            p.kind.message()
        ));
    }
    let (Some(a), Some(b)) = (was.concept(), is.concept()) else {
        return Err("the brief so rewritten is no brief".to_owned());
    };
    let (xa, xb) = (&a.arrangements, &b.arrangements);
    if xa.len() != xb.len() {
        return Err("the brief so rewritten weighs other states or alternatives".to_owned());
    }
    let near = |p: &[f64; 3], q: &[f64; 3]| p.iter().zip(q).all(|(u, v)| (u - v).abs() < 0.001);
    for (p, q) in xa.iter().zip(xb) {
        let state = p.state();
        let (bp, bq) = (p.boxes(), q.boxes());
        for (path, lo, hi) in &bp {
            match bq.iter().find(|(x, _, _)| x == path) {
                Some((_, l2, h2)) if near(lo, l2) && near(hi, h2) => {}
                Some((_, l2, h2)) => {
                    return Err(format!(
                        "in `{state}`, `{path}` would stand at {} where the old lines put it at {}",
                        span(l2, h2),
                        span(lo, hi)
                    ));
                }
                None => {
                    return Err(format!(
                        "in `{state}`, `{path}` would not be placed where the old lines place it"
                    ));
                }
            }
        }
        if bq.len() != bp.len() {
            return Err(format!(
                "in `{state}`, a box is placed the old lines do not place"
            ));
        }
        for (name, then) in p.closures() {
            let now = q
                .closures()
                .into_iter()
                .find(|(n, _)| *n == name)
                .map(|(_, c)| c);
            // not placed before and not placed after, for a different
            // reason, is the same layout (rulings on cad-core-110, question 7)
            let both_unplaced = matches!(
                (now.as_ref(), &then),
                (
                    Some(super::boxes::Closure::NotPlaced(_)),
                    super::boxes::Closure::NotPlaced(_)
                )
            );
            if !both_unplaced && now.as_ref() != Some(&then) {
                return Err(format!(
                    "in `{state}`, `{name}` would read {} where the old lines read {}",
                    now.as_ref().map_or_else(|| "nothing".to_owned(), closure),
                    closure(&then)
                ));
            }
        }
        if p.verdicts() != q.verdicts() {
            return Err(format!("in `{state}`, a limit's verdict differs"));
        }
    }
    Ok(())
}

/// What a connection does, as the report says it.
fn closure(c: &super::boxes::Closure) -> String {
    use super::boxes::Closure;
    match c {
        Closure::Places(p) => format!("places `{p}`"),
        Closure::Closes => "closes".to_owned(),
        Closure::Gap([x, y, z]) => format!("does not close, by {x} mm {y} mm {z} mm"),
        Closure::NotPlaced(why) => format!("not placed: {why}"),
        Closure::Released => "released".to_owned(),
        Closure::Misaligned(why) => format!("misaligned: {why}"),
    }
}

/// A box as the report prints it.
fn span(lo: &[f64; 3], hi: &[f64; 3]) -> String {
    let [x0, y0, z0] = *lo;
    let [x1, y1, z1] = *hi;
    format!("x {x0}..{x1}  y {y0}..{y1}  z {z0}..{z1}")
}

/// A flat brief with each use of `:allows` rewritten by the rule, and each
/// left as written listed, by its line. A brief that says no `:allows`, or
/// is refused, is given back as it is.
pub(super) fn rewrite(source: &str, lex: &Lexicon) -> Rewritten {
    let unchanged = || Rewritten {
        source: source.to_owned(),
        left: Vec::new(),
    };
    let stmts = statements(source);
    if !stmts.iter().any(|s| s.has("allows")) {
        return unchanged();
    }
    let was = crate::check::check(source, lex);
    if was.problems().iter().any(|p| p.is_error()) {
        return unchanged();
    }
    let text: Vec<&str> = source.lines().collect();
    let trailing = source.ends_with('\n');
    let product = stmts.first().map(|s| s.subject.clone()).unwrap_or_default();
    let states: Vec<State> = stmts
        .iter()
        .filter(|s| s.verb == "define" && s.value("kind") == Some("state"))
        .map(|s| State {
            path: s.subject.clone(),
            parent: s
                .subject
                .rsplit_once('.')
                .map(|(p, _)| p.to_owned())
                .unwrap_or_default(),
        })
        .collect();
    // the connections said to move, each once, in the order written
    let mut joints: Vec<String> = Vec::new();
    for s in stmts
        .iter()
        .filter(|s| s.verb == "connect" && s.has("allows"))
    {
        let path = match s.value("as") {
            Some(a) if s.has("to") => format!("{product}.{a}"),
            Some(_) | None => s.subject.clone(),
        };
        if !joints.contains(&path) {
            joints.push(path);
        }
    }
    let mut kept: Vec<Edits> = Vec::new();
    let mut left: Vec<Left> = Vec::new();
    let try_with = |so_far: &[Edits], e: &Edits| {
        let mut all: Vec<&Edits> = so_far.iter().collect();
        all.push(e);
        let is = crate::check::check(&applied(&text, &all, trailing), lex);
        same_layout(&was, &is)
    };
    for j in &joints {
        match plan(j, &stmts, &text, &states, &product) {
            Err((l, why)) => {
                // the use is listed; another line that stops it is named
                let first = stmts
                    .iter()
                    .find(|s| {
                        s.has("allows")
                            && (s.subject == *j
                                || (s.has("to")
                                    && s.value("as")
                                        .is_some_and(|a| format!("{product}.{a}") == *j)))
                    })
                    .map_or(l, |s| s.line);
                let why = if first == l {
                    why
                } else {
                    format!(
                        "line {}, `{}`: {why}",
                        l.saturating_add(1),
                        text.get(l).map_or("", |t| t.trim())
                    )
                };
                left.push((first, why));
            }
            Ok(p) => {
                // each `:turned` line as said, then the other way round
                let mut tries = vec![p.edits.clone()];
                for (line, flipped) in &p.flips {
                    let more: Vec<Edits> = tries
                        .iter()
                        .map(|t| {
                            let mut t = t.clone();
                            t.insert(*line, flipped.clone());
                            t
                        })
                        .collect();
                    tries.extend(more);
                }
                let mut why = None;
                let mut found = None;
                for t in tries {
                    match try_with(&kept, &t) {
                        Ok(()) => {
                            found = Some(t);
                            break;
                        }
                        Err(e) => {
                            if why.is_none() {
                                why = Some(e);
                            }
                        }
                    }
                }
                match found {
                    Some(t) => kept.push(t),
                    None => left.push((p.at, why.unwrap_or_default())),
                }
            }
        }
    }
    // each side said to move
    for s in stmts
        .iter()
        .filter(|s| s.verb == "define" && s.value("kind") == Some("interface") && s.has("allows"))
    {
        let mut e: Edits = BTreeMap::new();
        e.insert(s.line, side(s, text.get(s.line).copied().unwrap_or("")));
        match try_with(&kept, &e) {
            Ok(()) => kept.push(e),
            Err(why) => left.push((s.line, why)),
        }
    }
    let all: Vec<&Edits> = kept.iter().collect();
    left.sort_by_key(|(l, _)| *l);
    Rewritten {
        source: applied(&text, &all, trailing),
        left: left
            .into_iter()
            .map(|(l, why)| {
                let written = text.get(l).map_or("", |t| t.trim());
                format!(
                    "not rewritten: line {}: {written}: {why}",
                    l.saturating_add(1)
                )
            })
            .collect(),
    }
}
