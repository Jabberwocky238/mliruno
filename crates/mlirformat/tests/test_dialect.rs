//! MLIR's `test` dialect (mlir/test/lib/Dialect/Test), the plugin `test_dialect/`: every chunk of the corpus that holds a `test.*` op read with it, in the generic
//! form, the custom form mlir-opt prints and the upstream source, and each op as its typed struct.

mod common;

/// The plugin: the files of `tests/test_dialect/`
mod test_dialect {
    mod plugin;
    mod rules;
    mod test;
    mod test_ops;

    pub use plugin::TestPlugin;
}
use test_dialect::TestPlugin;

use std::fs;
use std::path::{Path, PathBuf};

use common::{Elided, Fixtures, Verdict};
use mlirformat::{MlirOpt, Module};
use moremath::ThreadSingle;

/// The upstream dialects and the plugin's `test`
fn opt() -> MlirOpt {
    let mut opt = MlirOpt::upstream();
    opt.plugin(&TestPlugin);
    opt
}

/// Whether `src` holds a `test.*` op, in either form
fn has_test_op(src: &str) -> bool {
    src.contains("\"test.") || src.split(|c: char| c.is_whitespace() || c == '=').any(|w| w.starts_with("test.") && w.len() > 5)
}

/// The files of `sub` (`generic`, `upstream` or `custom`) with a `test.*` op: all, not a sample
fn files(sub: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(Fixtures::at(sub)).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "mlir")).filter(|p| has_test_op(&fs::read_to_string(p).unwrap())).collect();
    files.sort();
    files
}

fn read<'s>(opt: &MlirOpt, src: &'s str) -> Result<Module<'s>, String> {
    opt.parse(src, &ThreadSingle).map_err(|e| at_line(&e.to_string(), src))
}

/// `msg` (`line:col: ..`) with the line of `src` it is at
fn at_line(msg: &str, src: &str) -> String {
    let line = msg.split(':').next().and_then(|l| l.parse::<usize>().ok()).and_then(|l| src.lines().nth(l.saturating_sub(1)));
    match line {
        Some(l) => format!("{msg}\n    | {}", l.trim()),
        None => msg.to_string(),
    }
}

/// Printed and read back, the same ops
fn roundtrip(opt: &MlirOpt, src: &str) -> Result<(), String> {
    let m = read(opt, src)?;
    let text = opt.print(&m, None, &[], &ThreadSingle).unwrap();
    let again = opt.parse(&text, &ThreadSingle).map_err(|e| format!("reparse: {}", at_line(&e.to_string(), &text)))?;
    let trees = |m: &Module<'_>| {
        let mut ts = Elided::module(m);
        ts.iter_mut().for_each(|t| Elided::optional_defaults(opt, t));
        format!("{ts:#?}")
    };
    let (was, back) = (trees(&m), trees(&again));
    if was == back {
        return Ok(());
    }
    let at = was.lines().zip(back.lines()).position(|(a, b)| a != b).unwrap_or(0);
    let near = |t: &str| t.lines().skip(at.saturating_sub(3)).take(5).map(str::trim).collect::<Vec<_>>().join(" ");
    Err(format!("print/parse mismatch: read `{}` / reread `{}`\n{text}", near(&was), near(&back)))
}

/// The chunks mlir-opt refuses (`fixtures/rejected/<name>.txt`): `<chunk>\t<parse|verify>\t..`
fn rejected(path: &Path, i: usize) -> bool {
    let list = fs::read_to_string(Fixtures::dir().join("rejected").join(path.with_extension("txt").file_name().unwrap())).unwrap_or_default();
    list.lines().any(|l| l.split('\t').next().and_then(|k| k.parse::<usize>().ok()) == Some(i))
}

/// Whether mlir-opt refuses chunk `i` of `path` as it reads it (`<chunk>\tparse\t..`)
fn rejected_on_parse(path: &Path, i: usize) -> bool {
    let list = fs::read_to_string(Fixtures::dir().join("rejected").join(path.with_extension("txt").file_name().unwrap())).unwrap_or_default();
    list.lines().any(|l| {
        let mut f = l.split('\t');
        f.next().and_then(|k| k.parse::<usize>().ok()) == Some(i) && f.next() == Some("parse")
    })
}

/// `check` on each chunk of each file of `sub` with a `test.*` op, the failures together; the
/// chunks P1-7 excludes (`fixtures/excluded.txt`: ops of no dialect, the `test.*` ops `TestOps.td`
/// does not define) left out
fn each_chunk(sub: &str, check: impl Fn(&Path, usize, &str) -> Result<(), String>) {
    let excluded = Fixtures::excluded();
    let key = if sub == "custom" { "generic" } else { sub };
    let (mut total, mut failures) = (0, Vec::new());
    for path in files(sub) {
        let src = fs::read_to_string(&path).unwrap();
        let skip = excluded.get(&format!("{key}/{}", path.file_name().unwrap().to_string_lossy()));
        for (i, chunk) in src.split("// -----").enumerate() {
            if !has_test_op(chunk) || skip.is_some_and(|s| s.contains(&i)) {
                continue;
            }
            total += 1;
            if let Err(e) = check(&path, i, chunk.trim_start_matches('-')) {
                failures.push(format!("{}#{i}: {e}", path.file_name().unwrap().to_string_lossy()));
            }
        }
    }
    assert!(total > 0, "no chunk of `{sub}` has a test op");
    assert!(failures.is_empty(), "{}/{total} chunks failed:\n{}", failures.len(), failures.join("\n\n"));
}

#[test]
fn every_test_op_is_registered() {
    let opt = opt();
    let names: Vec<_> = opt.op_names().filter(|n| n.starts_with("test.")).collect();
    assert!(names.len() > 400, "{} test ops", names.len());
}

#[test]
fn generic_form_roundtrips() {
    let opt = opt();
    each_chunk("generic", |_, _, src| roundtrip(&opt, src));
}

#[test]
fn custom_form_roundtrips() {
    let opt = opt();
    each_chunk("custom", |_, _, src| roundtrip(&opt, src));
}

#[test]
fn upstream_sources_roundtrip() {
    let opt = opt();
    each_chunk("upstream", |path, i, src| if rejected(path, i) { Ok(()) } else { roundtrip(&opt, src) });
}

/// Each test op printed in its custom form as mlir-opt prints it (`fixtures/custom`), read back the same
#[test]
fn custom_form_matches_mlir_opt() {
    let opt = opt();
    let verdicts = Fixtures::map_in(&opt, &files("generic"), |path, at, parent, visible, custom, aliases| {
        at.op.name.starts_with("test.").then(|| (path.file_name().unwrap().to_string_lossy().into_owned(), Fixtures::judge(&opt, at, parent, visible, custom, aliases)))
    });
    let mut tally = std::collections::BTreeMap::<&str, usize>::new();
    let mut failures = Vec::new();
    for (file, v) in &verdicts {
        let kind = match v {
            Verdict::Unknown => "unknown",
            Verdict::Generic => "generic",
            Verdict::Matched => "matched",
            Verdict::Reparsed => "reparsed",
            Verdict::Mismatch(text) => {
                failures.push(format!("{file}: not mlir-opt's: {text}"));
                "mismatch"
            }
            Verdict::Broken(why) => {
                failures.push(format!("{file}: {why}"));
                "broken"
            }
        };
        *tally.entry(kind).or_default() += 1;
    }
    println!("test: {} ops {tally:?}", verdicts.len());
    assert!(!tally.contains_key("unknown"), "test ops of no template");
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

/// The chunks of the test dialect's attributes and types mlir-opt does not read: this crate reads
/// (and verifies) them not either
#[test]
fn rejections_match_mlir_opt() {
    let opt = opt();
    let (mut total, mut failures) = (0, Vec::new());
    for path in fs::read_dir(Fixtures::at("upstream")).unwrap().map(|e| e.unwrap().path()) {
        let src = fs::read_to_string(&path).unwrap();
        for (i, chunk) in src.split("// -----").enumerate() {
            if !(chunk.contains("#test.") || chunk.contains("!test.")) || !rejected_on_parse(&path, i) {
                continue;
            }
            total += 1;
            if opt.parse(chunk.trim_start_matches('-'), &ThreadSingle).is_ok_and(|m| opt.verify(&m).is_ok()) {
                failures.push(format!("{}#{i}", path.file_name().unwrap().to_string_lossy()));
            }
        }
    }
    assert!(total > 0, "no rejected chunk of the test dialect's attributes or types");
    assert!(failures.is_empty(), "read although mlir-opt does not: {}", failures.join(", "));
}

/// Each test op of the corpus as its typed struct and back, unchanged
#[test]
fn ops_build_their_structs() {
    let opt = opt();
    let failures: Vec<String> = Fixtures::map_in(&opt, &files("generic"), |path, at, _, _, _, _| {
        let op = at.op;
        if !op.name.starts_with("test.") {
            return None;
        }
        let template = opt.template(&op.name)?;
        let why = match (template.build)(op.clone()) {
            Err((e, op)) => format!("`{}` built no struct: {e:?}", op.name),
            Ok(x) => match x.to_operation() {
                Ok(back) => {
                    let tree = |o: &mlirformat::Operation<'_>| {
                        let mut t = common::Tree::of(o, at.ir);
                        Elided::optional_defaults(&opt, &mut t);
                        // a struct has no values of its results: the IR it goes into numbers them
                        t.results.clear();
                        format!("{t:?}")
                    };
                    let (was, now) = (tree(op), tree(&back));
                    if was == now {
                        return None;
                    }
                    format!("`{}` back from its struct as\n  {now}\nwas\n  {was}", op.name)
                }
                Err(e) => format!("`{}`: no operation from its struct: {e:?}", op.name),
            },
        };
        Some(format!("{}: {why}", path.file_name().unwrap().to_string_lossy()))
    });
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

/// The plugin's `VerifyGroup` `test-func` runs only where both its dialects are loaded, and then
/// refuses what breaks its rule
#[test]
fn verify_group_runs_where_its_dialects_are_loaded() {
    let src = "\"test.valid\"() {test.group_forbidden} : () -> ()\n";
    let opt = opt();
    let m = read(&opt, src).unwrap();
    let e = opt.verify(&m).expect_err("the group refuses it").to_string();
    assert!(e.contains("test.group_forbidden"), "{e}");
    let clean = read(&opt, "\"test.valid\"() : () -> ()\n").unwrap();
    opt.verify(&clean).unwrap();
    let mut without = self::opt();
    assert!(without.unregister("func"));
    let m = read(&without, src).unwrap();
    without.verify(&m).expect("func not loaded: the group does not run");
}

/// A text of `TEST_DIALECT_SRC` read, printed and read back: for looking into one failure
/// (`TEST_DIALECT_SRC=... cargo test --test test_dialect -- --ignored one_text`)
#[test]
#[ignore]
fn one_text() {
    let src = std::env::var("TEST_DIALECT_SRC").expect("TEST_DIALECT_SRC");
    let opt = opt();
    match roundtrip(&opt, &src) {
        Ok(()) => {
            let m = opt.parse(&src, &ThreadSingle).unwrap();
            println!("ok:\n{}", opt.print(&m, None, &[], &ThreadSingle).unwrap());
            if std::env::var("TEST_DIALECT_DEBUG").is_ok() {
                for op in m.ops() {
                    println!("{:?}\n{:?}", op.properties, op.attributes);
                }
            }
        }
        Err(e) => panic!("{e}"),
    }
}
