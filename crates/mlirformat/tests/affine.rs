mod common;

use mlircontext::{AffineMap, IntegerSet};

fn bodies<'a>(src: &'a str, tag: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let (mut rest, open) = (src, format!("{tag}<"));
    while let Some(i) = rest.find(&open) {
        let body = &rest[i + open.len()..];
        let b = body.as_bytes();
        let (mut depth, mut end) = (1usize, None);
        for k in 0..b.len() {
            let arrow = (b[k] == b'>' && k > 0 && b[k - 1] == b'-') || (b[k] == b'>' && b.get(k + 1) == Some(&b'='));
            match b[k] {
                b'<' => depth += 1,
                b'>' if !arrow => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(k);
                        break;
                    }
                }
                _ => {}
            }
        }
        match end {
            Some(e) => {
                out.push(&body[..e]);
                rest = &body[e..];
            }
            None => break,
        }
    }
    out
}

/// Bodies mlir-opt writes that it reads back otherwise (no fixed point of mlir-opt itself): a sum
/// it keeps nested to the right prints `a + -(b) + c`, which reads nested to the left and prints
/// `a - (b) + c` (checked with mlir-opt 23.1.5; excluded as SPEC's excluded.txt does such chunks,
/// user 2026-12-04)
const NOT_A_FIXED_POINT: &[&str] = &["(d0)[s0, s1, s2, s3] -> (d0 + s0 + -(s0 - (s0 - s1) * s2) + s3)"];

/// Each `tag<..>` body of `src`, read by `read` and printed back, against the text
fn check(src: &str, tag: &str, read: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut bad = Vec::new();
    for body in bodies(src, tag) {
        if body.contains("{{") || body.contains("[[") || NOT_A_FIXED_POINT.contains(&body) {
            continue;
        }
        match read(body) {
            Some(back) => {
                let tidy = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
                if tidy(&back) != tidy(body) {
                    bad.push(format!("{tag}<{body}> printed back as <{back}>"));
                }
            }
            None => bad.push(format!("{tag}<{body}>: not read")),
        }
    }
    bad
}

#[test]
fn affine_bodies_round_trip() {
    let dir = common::Fixtures::at("custom");
    let (mut maps, mut sets, mut bad) = (0usize, 0usize, Vec::new());
    for path in common::Fixtures::sample(&dir) {
        let src = std::fs::read_to_string(&path).expect("read");
        maps += bodies(&src, "affine_map").len();
        sets += bodies(&src, "affine_set").len();
        let here = |b: Vec<String>| b.into_iter().map(|m| format!("{}: {m}", path.file_name().unwrap().to_string_lossy()));
        bad.extend(here(check(&src, "affine_map", |b| AffineMap::parse(b).map(|m| m.to_string()))));
        bad.extend(here(check(&src, "affine_set", |b| IntegerSet::parse(b).map(|s| s.to_string()))));
    }
    println!("affine_map {maps}, affine_set {sets}");
    assert!(bad.is_empty(), "{} failures:\n{}", bad.len(), bad.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn a_map_shows_against_operands() {
    let map = AffineMap::parse("(d0)[s0] -> (d0 + 1, s0 * 2, d0 floordiv 4)").expect("parse");
    let (dims, syms) = (["%i".to_string()], ["%n".to_string()]);
    let shown: Vec<String> = map.results.iter().map(|e| e.show_with(&dims, &syms)).collect();
    assert_eq!(shown, ["%i + 1", "%n * 2", "%i floordiv 4"]);
}

#[test]
fn a_store_has_no_result() {
    let mlir_opt = "module {
  func.func @f(%arg0: memref<4x16xf32>, %arg1: memref<4x16xf32>) {
    affine.for %arg2 = 0 to 4 {
      affine.for %arg3 = 0 to 16 {
        %0 = affine.load %arg0[%arg2, %arg3 + 1] : memref<4x16xf32>
        affine.store %0, %arg1[%arg2, %arg3] : memref<4x16xf32>
      }
    }
    return
  }
}
";
    let (ssa, aliases) = mlirformat::parse::<common::Upstream<'_>>(mlir_opt).expect("parse");
    assert_eq!(mlirformat::print(&ssa, &aliases, false).unwrap(), mlir_opt);
}
