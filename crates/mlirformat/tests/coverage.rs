//! Which ops of the upstream corpus the registry of every upstream dialect knows, dialect by
//! dialect: a dialect it has knows every op of it the corpus holds (but those its ODS does not
//! declare and the test dialect's transform extensions, which only `mlir-opt` registers).
//!
//! The corpus's ops are read off its generic form (`"ns.op"(`); how they print is `corpus.rs`.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use common::{Fixtures, Upstream};

const NOT_IN_ODS: &[&str] = &["affine.dma_start", "affine.dma_wait", "shape.print", "shape.unknown_shape"];

/// The test dialect's transform extensions (`test/lib`, `transform.test_*`, `transform.test.*`,
/// `transform.apply_patterns.transform.test_*`): only `mlir-opt` registers them.
fn test_extension(name: &str) -> bool {
    name.starts_with("transform.") && name.split('.').any(|s| s == "test" || s.starts_with("test_"))
}

/// The op names of a generic form: each `"ns.op"(`
fn op_names(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices("\"(").filter_map(|(at, _)| {
        let open = text[..at].rfind('"')?;
        let name = &text[open + 1..at];
        (name.contains('.') && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_'))).then_some(name)
    })
}

#[test]
fn op_coverage() {
    let known: BTreeSet<&str> = <Upstream<'_> as mlircontext::Registry>::specs().into_iter().map(|s| s.name).collect();
    let registered: BTreeSet<&str> = known.iter().filter_map(|n| n.split_once('.').map(|(ns, _)| ns)).collect();
    // dialect → op → (occurrences, known)
    let mut dialects: BTreeMap<String, BTreeMap<String, (usize, bool)>> = BTreeMap::new();
    for path in Fixtures::files() {
        let text = fs::read_to_string(&path).unwrap();
        for name in op_names(&text) {
            let ns = name.split_once('.').map_or("", |(ns, _)| ns);
            let e = dialects.entry(ns.into()).or_default().entry(name.into()).or_insert((0, known.contains(name)));
            e.0 += 1;
        }
    }
    println!("{:<16} {:>8} {:>8}  {:>12}  registered", "dialect", "ops", "known", "distinct ops");
    let mut failures = Vec::new();
    for (ns, ops) in &dialects {
        let total: usize = ops.values().map(|(n, _)| n).sum();
        let total_known: usize = ops.values().filter(|(_, k)| *k).map(|(n, _)| n).sum();
        let distinct_known = ops.values().filter(|(_, k)| *k).count();
        let is_registered = registered.contains(ns.as_str());
        println!("{:<16} {total:>8} {total_known:>8}  {distinct_known:>5}/{:<6}  {}", if ns.is_empty() { "(no dialect)" } else { ns.as_str() }, ops.len(), if is_registered { "yes" } else { "" });
        if is_registered {
            let missing: Vec<&String> = ops.iter().filter(|(name, (_, k))| !k && !NOT_IN_ODS.contains(&name.as_str()) && !test_extension(name)).map(|(name, _)| name).collect();
            if !missing.is_empty() {
                failures.push(format!("`{ns}` is registered but misses {missing:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
