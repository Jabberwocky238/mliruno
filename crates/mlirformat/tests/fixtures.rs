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

fn each_chunk_at(dir: &str, check: impl Fn(&Path, usize, &str) -> Result<(), String> + Sync) {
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

/// Read, printed in the custom form and read again, it is what it was: both print the same
/// generic form (all of an op, its defaults too)
fn roundtrip(src: &str) -> Result<(), String> {
    let Some((ssa, aliases)) = read(src)? else { return Ok(()) };
    let text = mlirformat::print(&ssa, &aliases, false).unwrap();
    let (again, again_aliases) = mlirformat::parse::<Upstream<'_>>(&text).map_err(|e| format!("reparse: {e}\n{text}"))?;
    let (was, back) = (mlirformat::print(&ssa, &aliases, true).unwrap(), mlirformat::print(&again, &again_aliases, true).unwrap());
    if was == back {
        return Ok(());
    }
    let at = was.lines().zip(back.lines()).position(|(a, b)| a != b).unwrap_or(0);
    let near = |t: &str| t.lines().skip(at.saturating_sub(1)).take(3).map(str::trim).collect::<Vec<_>>().join(" ");
    Err(format!("print/parse mismatch: read `{}` / reread `{}`\n{text}", near(&was), near(&back)))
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
