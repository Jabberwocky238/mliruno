//! 兼容 MLIR 的 fixture：mlir-opt 通用格式的每个块，读入再打印必须逐字节不变。
//!
//! fixture 由 `scripts/fixtures/gen_generic.py` 从上游 custom 形式生成（mlir-opt 的不动点）。
//! 环境变量不读（SPEC 第 3 节），筛选用测试参数：`cargo test --test fixtures -- --nocapture`。

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

const STACK: usize = 64 << 20;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/generic")
}

/// 第一处不同的行
fn first_diff(want: &str, got: &str) -> String {
    for (i, (w, g)) in want.lines().zip(got.lines()).enumerate() {
        if w != g {
            return format!("line {}:\n  want: {w}\n  got:  {g}", i + 1);
        }
    }
    format!("length: want {} lines, got {}", want.lines().count(), got.lines().count())
}

fn check(chunk: &str) -> Result<(), String> {
    let ssa = mlirformat::parse(chunk).map_err(|e| format!("parse: {e}"))?;
    let got = mlirformat::print(&ssa);
    if got == chunk { Ok(()) } else { Err(first_diff(chunk, &got)) }
}

#[test]
fn generic_round_trip() {
    let mut files: Vec<PathBuf> = fs::read_dir(dir()).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "mlir")).collect();
    files.sort();
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let (total, mut failures) = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                std::thread::Builder::new()
                    .stack_size(STACK)
                    .spawn_scoped(s, || {
                        let (mut total, mut failures) = (0usize, Vec::new());
                        while let Some(path) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                            let src = fs::read_to_string(path).unwrap();
                            for (i, chunk) in src.split("// -----\n").enumerate() {
                                total += 1;
                                if let Err(e) = check(chunk) {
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
    for f in &failures {
        eprintln!("{f}\n");
    }
    eprintln!("generic round trip: {} / {total} chunks pass", total - failures.len());
    assert!(failures.is_empty(), "{} of {total} chunks fail", failures.len());
}
