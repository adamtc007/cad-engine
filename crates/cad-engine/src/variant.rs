//! `variant` (T7.2, cad-core-026; its pack entry and op at T7.3, OQ5): a
//! named alternative of a design. A line `variant :as <name>` opens a block of that variant's own
//! lines — the lines after it, to the next blank line; one name may open
//! several (its mates in one place, its balloons in another). Each variant
//! is the design with its own blocks, their `variant` lines with them, and no
//! other's: the lines it does not hold are blanked, not removed, so every
//! line keeps its place and a problem is reported where it was written. The
//! checker reads the word in each (one name to a text, C0092).

/// The variants of `source`, in the order first named, each the design as
/// that variant builds it; empty where it names none.
pub(crate) fn variants(source: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = source.lines().collect();
    // each line's variant: `None` for the design's own, the opening line
    // its variant's
    let mut owner: Vec<Option<String>> = Vec::with_capacity(lines.len());
    let mut names: Vec<String> = Vec::new();
    let mut open: Option<String> = None;
    for l in &lines {
        if let Some(name) = opened(l) {
            if !names.contains(&name) {
                names.push(name.clone());
            }
            owner.push(Some(name.clone()));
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
        assert_eq!(
            v[0].1,
            "a\nvariant :as one   ( -- )\nb\nc\n\n\n\n\ne\nvariant :as one\nf\n"
        );
        assert_eq!(v[1].1, "a\n\n\n\n\nvariant :as two\nd\n\ne\n\n\n");
        assert!(variants("a\nb\n").is_empty());
    }
}
