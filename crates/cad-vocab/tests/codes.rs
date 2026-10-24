//! A diagnostic's code names one problem (Zed shows it, a reader looks it
//! up): no two kinds of problem, nor two mate refusals, are given one code.
//! Red at cad-core-007: an inconsistent loop mate was given C0074, the bad
//! choice point's; it is C0070, the code a loop-closing mate has had.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)] // AGENTS rule 7: test code

#[test]
fn every_code_names_one_problem() {
    let src = include_str!("../src/problem.rs");
    let mut seen: Vec<&str> = Vec::new();
    let mut twice = Vec::new();
    for (i, _) in src.match_indices("=> \"") {
        let code = &src[i + 4..i + 9];
        if !code.chars().next().is_some_and(|c| c == 'C' || c == 'W')
            || !code[1..].chars().all(|c| c.is_ascii_digit())
        {
            continue;
        }
        if seen.contains(&code) {
            twice.push(code);
        }
        seen.push(code);
    }
    assert!(seen.len() > 40, "{seen:?}");
    assert!(twice.is_empty(), "codes given twice: {twice:?}");
}
