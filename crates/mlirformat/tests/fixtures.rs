use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

mod common;

use common::{Fixtures, Upstream};
use mlircontext::SSA;
use mlirformat::ParseError;

const STACK: usize = 64 << 20;

fn each_chunk(dir: &str, check: impl Fn(&str) -> Result<(), String> + Sync) {
    each_chunk_at(dir, |_, _, chunk| check(chunk));
}

/// The chunks of `excluded.txt` mlir-opt itself prints otherwise once read back (`mlir-opt-not-a-fixed-point`,
/// user 2026-12-04), by file and chunk: a round trip cannot hold there. (The rest of the
/// list are chunks of ops of no dialect, which do not read here.)
fn not_fixed_points() -> std::collections::BTreeSet<(String, usize)> {
    let text = fs::read_to_string(Fixtures::dir().join("excluded.txt")).unwrap();
    text.lines()
        .filter_map(|l| {
            let mut f = l.split('\t');
            let (file, k, why) = (f.next()?, f.next()?.parse().ok()?, f.next()?);
            // the chunk in any form: the same IR read from its source, generic or custom text
            (why == "mlir-opt-not-a-fixed-point").then(|| (file.split_once('/').map_or(file, |(_, f)| f).to_string(), k))
        })
        .collect()
}

fn each_chunk_at(dir: &str, check: impl Fn(&Path, usize, &str) -> Result<(), String> + Sync) {
    let skip = not_fixed_points();
    let dir = Fixtures::at(dir);
    let files = Fixtures::sample(&dir);
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let (total, mut failures) = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                std::thread::Builder::new().stack_size(STACK).spawn_scoped(s, || {
                    let (mut total, mut failures) = (0, Vec::new());
                    while let Some(path) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let src = fs::read_to_string(path).unwrap();
                        for (i, chunk) in src.split("// -----").enumerate() {
                            if skip.contains(&(path.file_name().unwrap().to_string_lossy().into_owned(), i)) {
                                continue;
                            }
                            total += 1;
                            if let Err(e) = check(path, i, chunk.trim_start_matches('-')) {
                                failures.push(format!("{}#{i}: {e}", path.file_name().unwrap().to_string_lossy()));
                            }
                        }
                    }
                    (total, failures)
                })
                .unwrap()
            })
            .collect();
        workers.into_iter().map(|w| w.join().unwrap()).fold((0, Vec::new()), |(t, mut f), (n, more)| {
            f.extend(more);
            (t + n, f)
        })
    });
    failures.sort();
    assert!(failures.is_empty(), "{}/{total} chunks failed:\n{}", failures.len(), failures.join("\n"));
}

/// Whether `e` is the error of an op no dialect of the registry has: a chunk of one is not read
fn unregistered(e: &ParseError) -> bool {
    e.msg.starts_with("unregistered op")
}

/// A chunk read with every upstream dialect, and the attribute aliases it defines
type Read<'a> = (SSA<'a, Upstream<'a>>, Vec<(String, String)>);

/// `src` read; `None` where it holds an op of no upstream dialect
fn read(src: &str) -> Result<Option<Read<'_>>, String> {
    match mlirformat::parse::<Upstream<'_>>(src) {
        Ok(m) => Ok(Some(m)),
        Err(e) if unregistered(&e) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Printed, read back and printed again, the same text: the custom form and the generic form are
/// each a fixed point of the printer and the parser
fn roundtrip(src: &str) -> Result<(), String> {
    let Some((ssa, aliases)) = read(src)? else { return Ok(()) };
    for generic in [false, true] {
        let form = if generic { "generic" } else { "custom" };
        let text = mlirformat::print(&ssa, &aliases, generic).map_err(|_| format!("the printer failed ({form} form)"))?;
        let (again, again_aliases) = mlirformat::parse::<Upstream<'_>>(&text).map_err(|e| format!("reparse ({form}): {e}\n{text}"))?;
        let back = mlirformat::print(&again, &again_aliases, generic).map_err(|_| format!("the printer failed ({form} form, again)"))?;
        if back != text {
            let at = text.lines().zip(back.lines()).position(|(a, b)| a != b).unwrap_or(0);
            let line = |t: &str| t.lines().nth(at).unwrap_or("<end>").trim().to_string();
            return Err(format!("{form} form not a fixed point: printed `{}` / again `{}`", line(&text), line(&back)));
        }
    }
    Ok(())
}

fn rejected(path: &Path, i: usize) -> Option<Rejected> {
    let list = fs::read_to_string(Fixtures::dir().join("rejected").join(path.with_extension("txt").file_name()?)).ok()?;
    list.lines().find_map(|l| {
        let mut f = l.splitn(3, '\t');
        (f.next()?.parse::<usize>().ok()? == i).then(|| Rejected::try_from(f.next()?).ok()).flatten()
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rejected {
    Parse,
    Verify,
}

impl TryFrom<&str> for Rejected {
    type Error = ();
    fn try_from(s: &str) -> Result<Self, ()> {
        match s {
            "parse" => Ok(Self::Parse),
            "verify" => Ok(Self::Verify),
            _ => Err(()),
        }
    }
}

#[test]
fn upstream_sources_roundtrip() {
    each_chunk_at("upstream", |path, i, src| match rejected(path, i) {
        Some(_) => Ok(()),
        None => {
            roundtrip(src)?;
            let Some((ssa, _)) = read(src)? else { return Ok(()) };
            mlirformat::verify(&ssa).map_err(|e| format!("mlir-opt reads it, verify refuses: {e}"))
        }
    });
}

#[test]
fn upstream_rejections_match_mlir_opt() {
    let accepted_invalid = AtomicUsize::new(0);
    each_chunk_at("upstream", |path, i, src| match rejected(path, i) {
        // the test dialect's attributes and types: its plugin's to read (tests/test_dialect)
        Some(Rejected::Parse) if src.contains("#test.") || src.contains("!test.") => Ok(()),
        Some(Rejected::Parse) => match mlirformat::parse::<Upstream<'_>>(src) {
            Err(_) => Ok(()),
            Ok((ssa, _)) if mlirformat::verify(&ssa).is_err() => Ok(()),
            Ok(_) => Err("mlir-opt does not read it, this crate does".into()),
        },
        Some(Rejected::Verify) => {
            if mlirformat::parse::<Upstream<'_>>(src).is_ok_and(|(ssa, _)| mlirformat::verify(&ssa).is_ok()) {
                accepted_invalid.fetch_add(1, Ordering::Relaxed);
            }
            Ok(())
        }
        None => Ok(()),
    });
    println!("read although mlir-opt's verifier rejects them (not verified here): {} chunks", accepted_invalid.into_inner());
}

#[test]
fn generic_form_roundtrips_through_upstream_dialects() {
    each_chunk("generic", roundtrip);
}

#[test]
fn custom_form_roundtrips_through_upstream_dialects() {
    each_chunk("custom", roundtrip);
}
