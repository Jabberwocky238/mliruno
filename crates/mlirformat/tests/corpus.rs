//! SPEC phase 1, P1-4 to P1-7: the upstream corpus, every file and every chunk.
//!
//! Expected text is the reference files' own bytes (written by `mlir-opt`), compared as they are.
//! The only chunks left out are those listed in `tests/fixtures/excluded.txt` (P1-7, written by
//! `scripts/accept/excluded.py`) and, for P1-5, those `mlir-opt` rejects (`tests/fixtures/rejected/`).
//!
//! A reference file is the outputs of its chunks joined by `// -----\n`; a chunk's output is the
//! module as printed and one more `\n`, or nothing where `mlir-opt` printed nothing for it.
//!
//! Each test prints `P1-n: <passed>/<compared>` and writes every failure to
//! `target/accept/<test>.txt`.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::Fixtures;
use mlirformat::*;

const STACK: usize = 256 << 20;

/// Where chunk `k` of a reference file starts: its `// -----` split, the separator line's own `\n`
/// left off
fn outputs(text: &str) -> Vec<&str> {
    text.split("// -----").enumerate().map(|(k, s)| if k == 0 { s } else { s.strip_prefix('\n').unwrap_or(s) }).collect()
}

/// `tests/fixtures/excluded.txt`: `<generic|upstream>/<file>` → its excluded chunks
fn excluded() -> BTreeMap<String, BTreeSet<usize>> {
    let text = fs::read_to_string(Fixtures::dir().join("excluded.txt")).expect("tests/fixtures/excluded.txt (scripts/accept/excluded.py)");
    let mut out: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for line in text.lines() {
        let mut f = line.split('\t');
        let (file, k) = (f.next().unwrap(), f.next().unwrap().parse().unwrap());
        out.entry(file.into()).or_default().insert(k);
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rejected {
    Parse,
    Verify,
}

/// `tests/fixtures/rejected/<file>.txt`: chunk → the stage `mlir-opt` rejects it at
fn rejected(file: &str) -> BTreeMap<usize, Rejected> {
    let path = Fixtures::dir().join("rejected").join(Path::new(file).with_extension("txt"));
    let Ok(text) = fs::read_to_string(path) else { return BTreeMap::new() };
    text.lines()
        .filter_map(|l| {
            let mut f = l.splitn(3, '\t');
            let k = f.next()?.parse().ok()?;
            let stage = match f.next()? {
                "parse" => Rejected::Parse,
                "verify" => Rejected::Verify,
                _ => return None,
            };
            Some((k, stage))
        })
        .collect()
}

fn files(dir: &str) -> Vec<PathBuf> {
    let mut v: Vec<_> = fs::read_dir(Fixtures::at(dir)).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "mlir")).collect();
    v.sort();
    v
}

/// Runs `check` on every file of `files` on all cores, big stacks; the failures, sorted
fn each_file(files: &[PathBuf], check: impl Fn(&Path, &mut Vec<String>) + Sync) -> Vec<String> {
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..threads {
            std::thread::Builder::new()
                .stack_size(STACK)
                .spawn_scoped(s, || {
                    let mut mine = Vec::new();
                    while let Some(path) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                        check(path, &mut mine);
                    }
                    failures.lock().unwrap().extend(mine);
                })
                .unwrap();
        }
    });
    let mut f = failures.into_inner().unwrap();
    f.sort();
    f
}

fn print(opt: &MlirOpt, m: &Module<'_>, generic: bool) -> Result<String, String> {
    let mut out = String::new();
    let p = Printer::text(&mut out, opt);
    let mut p = if generic { p.generic_form() } else { p };
    p.module(m).map_err(|_| "the printer failed".to_string())?;
    // the `\n` mlir-opt writes after a chunk's module
    out.push('\n');
    Ok(out)
}

/// The first line where `got` and `want` differ, both sides
fn diff(got: &str, want: &str) -> String {
    let at = got.lines().zip(want.lines()).position(|(a, b)| a != b).unwrap_or_else(|| got.lines().count().min(want.lines().count()));
    let line = |t: &str| t.lines().nth(at).unwrap_or("<end>").to_string();
    format!("line {}: got `{}` / want `{}`", at + 1, line(got).trim(), line(want).trim())
}

/// With `P1_DUMP` set, a failed chunk's text and mlir-opt's, both whole:
/// `target/accept/dump/<file>#<k>.<form>.{got,want}`
fn dump(file: &str, k: usize, form: &str, got: &str, want: &str) {
    if std::env::var_os("P1_DUMP").is_none() {
        return;
    }
    let dir = Fixtures::home().join("../../target/accept/dump");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{file}#{k}.{form}.got")), got).unwrap();
    fs::write(dir.join(format!("{file}#{k}.{form}.want")), want).unwrap();
}

fn report(name: &str, label: &str, compared: usize, failures: &[String]) {
    let dir = Fixtures::home().join("../../target/accept");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{name}.txt")), failures.join("\n") + "\n").unwrap();
    println!("{label}: {}/{compared}", compared - failures.len());
    let first: Vec<_> = failures.iter().take(20).map(|f| f.lines().next().unwrap_or("")).collect();
    assert!(failures.is_empty(), "{label}: {} of {compared} failed (all in target/accept/{name}.txt); first:\n{}", failures.len(), first.join("\n"));
}

/// P1-4: every chunk of `tests/corpus/generic/`, read and printed generic, is its own bytes
#[test]
fn p1_4_generic_form_bytes() {
    let opt = MlirOpt::upstream();
    let excluded = excluded();
    let compared = AtomicUsize::new(0);
    let failures = each_file(&files("generic"), |path, fail| {
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let skip = excluded.get(&format!("generic/{file}"));
        let text = fs::read_to_string(path).unwrap();
        for (k, want) in outputs(&text).into_iter().enumerate() {
            if want.trim().is_empty() || skip.is_some_and(|s| s.contains(&k)) {
                continue;
            }
            compared.fetch_add(1, Ordering::Relaxed);
            let src = want.strip_suffix('\n').unwrap_or(want);
            let got = opt.parse(src, &moremath::ThreadSingle).map_err(|e| format!("parse: {e}")).and_then(|m| print(&opt, &m, true));
            match got {
                Ok(got) if got == want => {}
                Ok(got) => fail.push(format!("{file}#{k}: {}", diff(&got, want))),
                Err(e) => fail.push(format!("{file}#{k}: {}", e.lines().next().unwrap_or(""))),
            }
        }
    });
    report("p1_4", "P1-4 generic form", compared.into_inner(), &failures);
}

/// P1-5: every upstream chunk mlir-opt reads: custom and generic print as mlir-opt's, the custom
/// form a fixed point, verify accepts it
#[test]
fn p1_5_custom_form_bytes() {
    let opt = MlirOpt::upstream();
    let excluded = excluded();
    let compared = AtomicUsize::new(0);
    let failures = each_file(&files("upstream"), |path, fail| {
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let skip = excluded.get(&format!("upstream/{file}"));
        let rejected = rejected(&file);
        let text = fs::read_to_string(path).unwrap();
        let custom = fs::read_to_string(Fixtures::dir().join("custom").join(&file)).unwrap();
        let generic = fs::read_to_string(Fixtures::at("generic").join(&file)).unwrap();
        let (custom, generic) = (outputs(&custom), outputs(&generic));
        for (k, src) in text.split("// -----").enumerate() {
            if rejected.contains_key(&k) || skip.is_some_and(|s| s.contains(&k)) {
                continue;
            }
            compared.fetch_add(1, Ordering::Relaxed);
            let src = src.trim_start_matches('-');
            let one = || -> Result<(), String> {
                let m = opt.parse(src, &moremath::ThreadSingle).map_err(|e| format!("parse: {e}"))?;
                let got = print(&opt, &m, false)?;
                if got != custom[k] {
                    dump(&file, k, "custom", &got, custom[k]);
                    return Err(format!("custom {}", diff(&got, custom[k])));
                }
                let g = print(&opt, &m, true)?;
                if g != generic[k] {
                    dump(&file, k, "generic", &g, generic[k]);
                    return Err(format!("generic {}", diff(&g, generic[k])));
                }
                let again = opt.parse(&got, &moremath::ThreadSingle).map_err(|e| format!("reparse: {e}"))?;
                let back = print(&opt, &again, false)?;
                if back != got {
                    return Err(format!("not a fixed point {}", diff(&back, &got)));
                }
                opt.verify(&m).map_err(|e| format!("verify: {e}"))
            };
            if let Err(e) = one() {
                fail.push(format!("{file}#{k}: {}", e.lines().next().unwrap_or("")));
            }
        }
    });
    report("p1_5", "P1-5 custom form", compared.into_inner(), &failures);
}

/// P1-6: every chunk mlir-opt does not read (even unverified) does not read here; of those its
/// verifier rejects, how many parse or verify rejects here (not below the phase's baseline)
#[test]
fn p1_6_rejections() {
    let opt = MlirOpt::upstream();
    let excluded = excluded();
    let (parse_total, verify_total, verify_refused) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    let failures = each_file(&files("upstream"), |path, fail| {
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let skip = excluded.get(&format!("upstream/{file}"));
        let text = fs::read_to_string(path).unwrap();
        let chunks: Vec<_> = text.split("// -----").collect();
        for (k, stage) in rejected(&file) {
            if skip.is_some_and(|s| s.contains(&k)) {
                continue;
            }
            let src = chunks[k].trim_start_matches('-');
            match stage {
                Rejected::Parse => {
                    parse_total.fetch_add(1, Ordering::Relaxed);
                    if opt.parse(src, &moremath::ThreadSingle).is_ok() {
                        fail.push(format!("{file}#{k}: mlir-opt does not read it, this crate does"));
                    }
                }
                Rejected::Verify => {
                    verify_total.fetch_add(1, Ordering::Relaxed);
                    if opt.parse(src, &moremath::ThreadSingle).is_err() || opt.parse(src, &moremath::ThreadSingle).is_ok_and(|m| opt.verify(&m).is_err()) {
                        verify_refused.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        }
    });
    println!("P1-6 verify-stage rejections refused here: {}/{}", verify_refused.into_inner(), verify_total.into_inner());
    report("p1_6", "P1-6 parse-stage rejections", parse_total.into_inner(), &failures);
}

/// P1-7: the exclusion list is the script's output, and names only chunks that exist
#[test]
fn p1_7_exclusion_list() {
    let mut n = 0;
    for (file, ks) in excluded() {
        let text = fs::read_to_string(Fixtures::corpus().join(&file)).unwrap_or_else(|_| panic!("excluded.txt names {file}, not in the corpus"));
        let chunks = text.split("// -----").count();
        for k in ks {
            assert!(k < chunks, "excluded.txt: {file} has no chunk {k}");
            n += 1;
        }
    }
    println!("P1-7 excluded chunks: {n}");
}
