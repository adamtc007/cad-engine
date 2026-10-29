//! An options table's rows (T7.5, cad-core-029-R5; the ruling on
//! cad-core-028 OQ5, filled at render as ruled on cad-core-029-R4 OQ1): a
//! configuration each, its TCP, its whole mass and its least support margin
//! with the instance and the position, read from its build. A plain build
//! has no facts of the other configurations yet: its rows carry the names.

use crate::cache::Budget;
use crate::outcome::Outcome;

/// What an assembly is built within: its kernel budget, and its options
/// table's rows.
#[derive(Clone, Copy)]
pub(crate) struct Within<'a> {
    pub(crate) budget: &'a Budget,
    pub(crate) options: &'a [[String; 4]],
}

/// What a cell shows where a build has no fact for it.
const NONE: &str = "\u{2014}";

/// The rows of `facts`'s configurations, in its order.
pub(crate) fn rows(facts: &Outcome) -> Vec<[String; 4]> {
    facts
        .variants()
        .iter()
        .map(|(name, v)| {
            let a = v.assembly();
            let tcp = a
                .and_then(|a| a.frames.iter().find(|f| f.name == "tcp"))
                .map_or(NONE.to_owned(), |f| {
                    let [x, y, z] = f.origin;
                    format!("{x:.1}, {y:.1}, {z:.1}")
                });
            let mass = a
                .and_then(|a| a.mass)
                .map_or(NONE.to_owned(), |m| format!("{:.1}", m.kg));
            let margin = a
                .and_then(|a| {
                    a.travel
                        .iter()
                        .filter_map(|t| t.support_margin.map(|m| (m, t)))
                        .min_by(|p, q| p.0.total_cmp(&q.0))
                })
                .map_or(NONE.to_owned(), |(m, t)| {
                    format!("{m:.1} ({} at {} {})", t.instance, t.at, t.unit)
                });
            [name.clone(), tcp, mass, margin]
        })
        .collect()
}

/// The rows for the configurations `names`: those `facts` gives, else each
/// name with nothing known.
pub(crate) fn for_names(names: &[String], facts: Option<&[[String; 4]]>) -> Vec<[String; 4]> {
    names
        .iter()
        .map(|n| {
            facts
                .and_then(|f| f.iter().find(|r| r[0] == *n))
                .cloned()
                .unwrap_or_else(|| [n.clone(), NONE.to_owned(), NONE.to_owned(), NONE.to_owned()])
        })
        .collect()
}
