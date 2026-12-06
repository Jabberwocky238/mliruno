//! 兼容 MLIR 的 fixture：mlir-opt 的通用格式与 custom 形式，读入再打印必须逐字节不变。
//!
//! fixture 由 `scripts/fixtures/gen_generic.py`、`gen_custom.py` 生成（mlir-opt 的不动点），
//! `generic/` 与 `custom/` 中同名文件的块一一对应。解析要求每个 op 都落到已注册的结构体，
//! 所以只跑全部 op 都属于已注册方言的块；随方言增加逐步扩大。

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use mlircontext::Context;
use mlirformat::Dialects;

const STACK: usize = 64 << 20;

/// 已注册的上游方言
fn registered() -> (Dialects, Vec<&'static str>) {
    (Dialects::new(), Vec::new())
}

fn dir(kind: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(kind)
}

/// 块中所有 op 是否都属于 `namespaces`（按通用格式里的 `"dialect.op"(` 判断）
fn covered(generic: &str, namespaces: &[&str]) -> bool {
    let mut any = false;
    for (i, _) in generic.match_indices("\"(") {
        let start = generic[..i].rfind('"').map_or(0, |q| q + 1);
        let name = &generic[start..i];
        let Some((ns, _)) = name.split_once('.') else { return false };
        if !namespaces.contains(&ns) {
            return false;
        }
        any = true;
    }
    any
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

fn check(d: &Dialects, ctx: &Context, generic: &str, custom: &str) -> Result<(), String> {
    let g = mlirformat::parse(d, ctx, generic).map_err(|e| format!("parse generic: {e}"))?;
    let out = mlirformat::print(d, ctx, &g, true);
    if out != generic {
        return Err(format!("generic -> generic {}", first_diff(generic, &out)));
    }
    if custom.trim().is_empty() {
        return Ok(());
    }
    let out = mlirformat::print(d, ctx, &g, false);
    if out != custom {
        return Err(format!("generic -> custom {}", first_diff(custom, &out)));
    }
    let c = mlirformat::parse(d, ctx, custom).map_err(|e| format!("parse custom: {e}"))?;
    let out = mlirformat::print(d, ctx, &c, false);
    if out != custom {
        return Err(format!("custom -> custom {}", first_diff(custom, &out)));
    }
    let out = mlirformat::print(d, ctx, &c, true);
    if out != generic {
        return Err(format!("custom -> generic {}", first_diff(generic, &out)));
    }
    Ok(())
}

#[test]
fn round_trip() {
    let (dialects, namespaces) = registered();
    let ctx = Context::new();
    let mut files: Vec<PathBuf> = fs::read_dir(dir("generic")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "mlir")).collect();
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
                            let generic = fs::read_to_string(path).unwrap();
                            let custom = fs::read_to_string(dir("custom").join(path.file_name().unwrap())).unwrap_or_default();
                            let customs: Vec<&str> = custom.split("// -----\n").collect();
                            for (i, chunk) in generic.split("// -----\n").enumerate() {
                                if !covered(chunk, &namespaces) {
                                    continue;
                                }
                                total += 1;
                                if let Err(e) = check(&dialects, &ctx, chunk, customs.get(i).copied().unwrap_or("")) {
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
    eprintln!("round trip ({}): {} / {total} chunks pass", namespaces.join(", "), total - failures.len());
    assert!(failures.is_empty(), "{} of {total} chunks fail", failures.len());
}
