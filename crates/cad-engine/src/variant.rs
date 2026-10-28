//! `variant` (T7.2, cad-core-026; ruled at entry, its pack entry the owner's:
//! examples/toolroom-lathe/PROPOSED-variant.dsl): a named alternative of a
//! design. A line `variant :as <name>` opens a block of that variant's own
//! lines — the lines after it, to the next blank line; one name may open
//! several (its mates in one place, its balloons in another). Each variant
//! is the design with its own blocks and no other's: the lines it does not
//! hold are blanked, not removed, so every line keeps its place and a
//! problem is reported where it was written. Behind the design machinery
//! until the entry is in the pack, as `let` was.

/// The variants of `source`, in the order first named, each the design as
/// that variant builds it; empty where it names none.
pub(crate) fn variants(source: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = source.lines().collect();
    // each line's variant: `None` for the design's own, the opening line
    // itself `Some` of its own
    let mut owner: Vec<Option<String>> = Vec::with_capacity(lines.len());
    let mut names: Vec<String> = Vec::new();
    let mut open: Option<String> = None;
    for l in &lines {
        if let Some(name) = opened(l) {
            if !names.contains(&name) {
                names.push(name.clone());
            }
            owner.push(Some(String::new()));
            open = Some(name);
        } else if l.trim().is_empty() {
            owner.push(None);
            open = None;
        } else {
            owner.push(open.clone());
        }
    }
    names
        .iter()
        .map(|name| {
            let mut text = String::with_capacity(source.len());
            for (l, o) in lines.iter().zip(&owner) {
                if o.as_ref().is_none_or(|o| o == name) {
                    text.push_str(l);
                }
                text.push('\n');
            }
            (name.clone(), text)
        })
        .collect()
}

/// The name a `variant :as <name>` line opens, if it is one.
fn opened(line: &str) -> Option<String> {
    let mut words = line.split_whitespace();
    if words.next()? != "variant" || words.next()? != ":as" {
        return None;
    }
    words.next().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_variant_holds_its_own_blocks_and_every_line_keeps_its_place() {
        let src =
            "a\nvariant :as one   ( -- )\nb\nc\n\nvariant :as two\nd\n\ne\nvariant :as one\nf\n";
        let v = variants(src);
        let names: Vec<&str> = v.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["one", "two"]);
        assert_eq!(v[0].1, "a\n\nb\nc\n\n\n\n\ne\n\nf\n");
        assert_eq!(v[1].1, "a\n\n\n\n\n\nd\n\ne\n\n\n");
        assert!(variants("a\nb\n").is_empty());
    }
}
