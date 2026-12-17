//! The brief as the check prints it (cut from brief.rs, cad-core-084): the
//! report a brief standing by itself gives (`printed`, and beside the
//! domain it names, `printed_beside` and `printed_beside_later`), the list
//! alone of what it rests on (`listed`, as `Asking` asks), and the delta
//! between the V&S it names and another version (`VsDelta`, `delta`); and
//! the brief printed in the other form, nested or flat (`in_nested_form`,
//! `in_flat_form`, cad-core-103).

use super::{Concept, Shown, Source, domain, sections_of};
use crate::check::Report;
use crate::lexicon::Lexicon;
use crate::problem::{Problem, ProblemKind};

/// A brief printed nested (`--print nested`, cad-core-103; the design of
/// cad-core-102, answer 4): the text, every statement and path as the brief
/// says them, each statement inside the thing its path is under; and each
/// statement the print moved from its written place, its verb and subject,
/// so nothing moves silently. A nested brief prints as the printer writes
/// it. The brief's own refusals are the check's: print one that checks.
///
/// A brief that says `:allows` prints in the form that replaces it, by the
/// rule of `rewrite` (cad-core-110); each use left as written is listed
/// after the statements moved, by its line, saying why.
pub fn in_nested_form(source: &str, lex: &Lexicon) -> (String, Vec<String>) {
    let p = super::nested::nested(source, lex);
    let mut said = p.moved;
    said.extend(p.left);
    (p.text, said)
}

/// A brief printed flat (`--print flat`, cad-core-103): a nested brief's
/// statements as it expands them, one to a line in the order written, with
/// their full paths, the comments in place; a flat brief as it is. A brief
/// that says `:allows` prints in the form that replaces it (cad-core-110),
/// and each use left as written is listed, by its line, saying why.
pub fn in_flat_form(source: &str, lex: &Lexicon) -> (String, Vec<String>) {
    let p = super::nested::flat(source, lex);
    (p.text, p.left)
}

/// What the check is asked to list of a brief (cad-core-056).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asking {
    /// The statements resting on the section numbered (and on the sections
    /// under it), and the modules whose capability does.
    RestsOn(String),
    /// The statements that say neither what they rest on nor what was
    /// chosen.
    Nothing,
    /// Each thing chosen, with its text.
    Chosen,
    /// A statement's trail, by its path (`--trail`, cad-core-109; rulings
    /// on cad-core-102, question 7): each encloser up to its capability's
    /// `:provides`, each step's `:rests-on`, and what it serves.
    Trail(String),
}

/// A brief standing by itself, as the command prints it and cad-mcp's
/// `check` gives it (T8.8, cad-core-050): `Ok` with the report — the tree,
/// the connections, where the design stands, the boxes and the verdicts in
/// each state with each combination of alternatives, side by side where
/// more than one is weighed, and the open questions — a limit not met
/// included, since a breach is a report and not an error; `Err` with each
/// refusal at its line, or where the source states no product and so is no
/// brief. Warnings follow the report.
///
/// `vs` is the text of the V&S the product names (`Concept::vision_and_scope`,
/// read from the brief's file by the caller), `None` where it is not read:
/// each section a statement rests on that is no numbered heading of it, or
/// a V&S not found, is an open question by name, not a refusal (cad-core-056).
pub fn printed(report: &Report, vs: Option<&str>) -> Result<String, String> {
    let line = |p: &Problem| {
        format!(
            "  line {}  {} {}\n",
            p.loc.line,
            p.kind.code(),
            p.kind.message()
        )
    };
    let (errors, warnings): (Vec<&Problem>, Vec<&Problem>) =
        report.problems().iter().partition(|p| p.is_error());
    if !errors.is_empty() {
        let mut out = "refused\n".to_owned();
        out.extend(errors.into_iter().map(line));
        return Err(out);
    }
    let Some(c) = report.concept() else {
        return Err(
            "refused\n  not a brief: it states no product (`define <product> :kind product`)\n"
                .to_owned(),
        );
    };
    let more = c.unfound(vs);
    let mut out = Shown {
        c,
        more: &more,
        domain: None,
    }
    .to_string();
    if !warnings.is_empty() {
        out.push_str("warnings\n");
        out.extend(warnings.into_iter().map(line));
    }
    Ok(out)
}

/// A brief as `printed` gives it, and where its product names the domain it
/// was made from (`:domain`, cad-core-079), beside that domain: one section
/// more, after `sources`, of how many of the domain's kinds are here, those
/// left out, its own and where it departs, each with both values, matched by
/// path under the root alone. Reported, never refused; where the design
/// stands does not change, and every other line is the design's own.
///
/// `domain` is the domain's file checked (`check`), read by the caller from
/// beside the brief's file and within the project; `None` where it was not
/// read. A design naming a domain not read, refused, or not a domain is
/// refused, at its product's line. A brief naming none is `printed`.
pub fn printed_beside(
    report: &Report,
    vs: Option<&str>,
    domain: Option<&Report>,
) -> Result<String, String> {
    printed_beside_later(report, vs, domain, None)
}

/// A brief as `printed_beside` gives it, and where a later version of the
/// domain it names is beside that domain (`later`, its path as the design
/// would name it; `later_version` finds it), one line more in the domain
/// section saying so (cad-core-080). `None` is `printed_beside`.
pub fn printed_beside_later(
    report: &Report,
    vs: Option<&str>,
    domain: Option<&Report>,
    later: Option<&str>,
) -> Result<String, String> {
    let alone = printed(report, vs)?;
    let Some((c, (file, at))) = report
        .concept()
        .and_then(|c| c.made_from.as_ref().map(|m| (c, m)))
    else {
        return Ok(alone);
    };
    let refused = |why: String| {
        let k = ProblemKind::Brief {
            file: String::new(),
            why: format!("line {at}: `:domain \"{file}\"`: {why}"),
        };
        format!("refused\n  line {at}  {} {}\n", k.code(), k.message())
    };
    let Some(other) = domain else {
        return Err(refused(
            "it was not read: a domain is read relative to the brief that names it, within the project".to_owned(),
        ));
    };
    let theirs = match other.concept() {
        _ if other.problems().iter().any(Problem::is_error) => {
            return Err(refused("it is refused: check it by itself".to_owned()));
        }
        Some(t) if t.domain => t,
        Some(_) | None => {
            return Err(refused(
                "it is no domain: a domain says so in its product's place (`define <name> :kind domain`)"
                    .to_owned(),
            ));
        }
    };
    let section = domain::compared(c, theirs, file).later(later);
    let more = c.unfound(vs);
    let mut out = Shown {
        c,
        more: &more,
        domain: Some(&section),
    }
    .to_string();
    // the warnings follow, as `printed` gives them
    if let Some(i) = alone.find("warnings\n") {
        out.push_str(alone.get(i..).unwrap_or_default());
    }
    Ok(out)
}

/// What a brief rests on, as asked (cad-core-056): `Ok` with the list
/// alone, each statement by its line; `Err` with the refusal `printed`
/// gives, where the brief is refused or is no brief.
pub fn listed(report: &Report, asking: &Asking) -> Result<String, String> {
    printed(report, None)?;
    report
        .concept()
        .map(|c| c.listed(asking))
        .ok_or_else(|| "refused\n  not a brief\n".to_owned())
}

/// The delta between the V&S a brief names and another version of it
/// (cad-core-061; the owner's ruling of 2026-12-05): section by section, by
/// number, the sections that read differently, those gone, those new, and
/// how many read the same; with the brief's statements on each.
pub struct VsDelta<'a> {
    concept: &'a Concept,
    named: String,
    against: String,
    /// By number and title (the version given's).
    changed: Vec<(String, String)>,
    /// By number and title (the named version's).
    gone: Vec<(String, String)>,
    new: Vec<(String, String)>,
    /// By number and title (the version given's).
    same: Vec<(String, String)>,
    /// The version given's sections in the order written, and then the
    /// named version's that are gone.
    order: Vec<String>,
}

/// What is drawn under a section: how many lines, and their text.
type Drawn<'a> = &'a dyn Fn(&str) -> (usize, String);

impl VsDelta<'_> {
    /// The delta as the check prints it (cad-core-062): the counts, then
    /// one line for each section, by number and heading: how it reads
    /// (differently, gone, new, the same), how many statements rest on it
    /// and, where `drawn` is given (a design's), how many are drawn under
    /// it. `drawn` gives, for a section, how many lines are drawn under it
    /// and what is drawn (the part files and designs to rebuild). `in_full`
    /// prints, as before, each section that reads differently with the
    /// statements resting on it and what is drawn under it, each section
    /// gone with the statements left resting on nothing that exists (of a
    /// design whose own part it is, its statements naming no section too,
    /// cad-core-089), each section new, and the count of those that read the
    /// same.
    pub fn printed(&self, drawn: Option<Drawn<'_>>, in_full: bool) -> String {
        let one =
            |n: usize, one: &str, more: &str| format!("{n} {}", if n == 1 { one } else { more });
        let mut out = format!(
            "delta  {}, the V&S the brief names, against {}\n",
            self.named, self.against
        );
        out.push_str(&format!(
            "sections  {}, {} gone, {} new, {}\n",
            one(self.changed.len(), "reads differently", "read differently"),
            self.gone.len(),
            self.new.len(),
            one(self.same.len(), "reads the same", "read the same"),
        ));
        if !in_full {
            out.push_str(&self.summary(drawn));
            return out;
        }
        let drawn_text = |n: &str| drawn.map_or_else(String::new, |f| f(n).1);
        let indented = |text: &str, by: &str| -> String {
            text.lines().map(|l| format!("{by}{l}\n")).collect()
        };
        if !self.changed.is_empty() {
            out.push_str("reads differently\n");
        }
        for (n, title) in &self.changed {
            out.push_str(&format!("  {n}  {title}\n"));
            out.push_str(&indented(
                &self.concept.listed(&Asking::RestsOn(n.clone())),
                "    ",
            ));
            out.push_str(&indented(&drawn_text(n), "    "));
        }
        if !self.gone.is_empty() {
            out.push_str("gone\n");
        }
        for (n, title) in &self.gone {
            out.push_str(&format!("  {n}  {title}\n"));
            out.push_str("    left resting on nothing that exists\n");
            // of a design whose own part of the V&S the section is, each
            // statement naming no section rests on it (cad-core-089; rulings
            // on cad-core-085, open question 1)
            let own = self.concept.own.iter().any(|o| o == n);
            let left: Vec<&Source> = self
                .concept
                .sources
                .iter()
                .filter(|x| x.rests_on.iter().any(|s| s == n) || (own && x.rests_on.is_empty()))
                .collect();
            if left.is_empty() {
                out.push_str("      none\n");
            }
            for x in left {
                out.push_str(&format!(
                    "      line {}  {}\n",
                    x.line,
                    self.concept.shown(x)
                ));
            }
        }
        if !self.new.is_empty() {
            out.push_str("new\n");
        }
        for (n, title) in &self.new {
            out.push_str(&format!("  {n}  {title}: nothing rests on it yet\n"));
        }
        if !self.same.is_empty() {
            out.push_str("reads the same\n");
            out.push_str(&format!(
                "  {}: what rests on {} stands\n",
                one(self.same.len(), "section", "sections"),
                if self.same.len() == 1 { "it" } else { "them" }
            ));
        }
        out
    }

    /// One line for each section (cad-core-062).
    fn summary(&self, drawn: Option<Drawn<'_>>) -> String {
        let reads = |n: &str| -> (&str, &str) {
            let ways = [
                (&self.changed, "reads differently"),
                (&self.gone, "gone"),
                (&self.new, "new"),
                (&self.same, "the same"),
            ];
            ways.iter()
                .find_map(|(v, how)| {
                    v.iter()
                        .find(|(m, _)| m == n)
                        .map(|(_, t)| (t.as_str(), *how))
                })
                .unwrap_or(("", "the same"))
        };
        let mut out = String::new();
        for n in &self.order {
            let (title, how) = reads(n);
            let resting = self.concept.resting_on(n);
            out.push_str(&format!(
                "  {n}  {title}: {how}, {resting} {} on it",
                if resting == 1 {
                    "statement rests"
                } else {
                    "statements rest"
                },
            ));
            if let Some(f) = drawn {
                out.push_str(&format!(", {} drawn under it", f(n).0));
            }
            out.push('\n');
        }
        out.push_str(
            "a section's statements: ask for them by the section (rests_on, --rests-on); the whole delta: in_full, --in-full\n",
        );
        out
    }
}

/// The delta between the V&S a brief names (`named`, its text) and another
/// version of it (`against`, its text; `against_path` its name as the
/// caller was given it), cad-core-061. `Err` with the refusal `printed`
/// gives where the brief is refused or is no brief, or why there is no
/// delta where it names no V&S. api::brief is given text, never a path to
/// open.
pub fn delta<'a>(
    report: &'a Report,
    named: &str,
    against: &str,
    against_path: &str,
) -> Result<VsDelta<'a>, String> {
    printed(report, None)?;
    let concept = report
        .concept()
        .ok_or_else(|| "refused\n  not a brief\n".to_owned())?;
    let Some(named_path) = concept.vision_and_scope() else {
        return Err(format!(
            "no delta\n  `{}` names no V&S (`:vision-and-scope`): there is nothing to compare\n",
            concept.product
        ));
    };
    let (was, is) = (sections_of(named), sections_of(against));
    let mut d = VsDelta {
        concept,
        named: named_path.to_owned(),
        against: against_path.to_owned(),
        changed: Vec::new(),
        gone: Vec::new(),
        new: Vec::new(),
        same: Vec::new(),
        order: Vec::new(),
    };
    for w in &was {
        match is.iter().find(|s| s.number == w.number) {
            None => d.gone.push((w.number.clone(), w.title.clone())),
            Some(s) if s.text == w.text => d.same.push((s.number.clone(), s.title.clone())),
            Some(s) => d.changed.push((s.number.clone(), s.title.clone())),
        }
    }
    for s in &is {
        if !was.iter().any(|w| w.number == s.number) {
            d.new.push((s.number.clone(), s.title.clone()));
        }
    }
    d.order = is.iter().map(|s| s.number.clone()).collect();
    d.order.extend(d.gone.iter().map(|(n, _)| n.clone()));
    Ok(d)
}
