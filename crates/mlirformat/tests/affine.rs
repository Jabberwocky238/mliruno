mod common;

use mlirformat::{AffineMapText as Map, IntegerSetText as Set};
use std::fmt::Display;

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

fn check<'a, T>(src: &'a str, tag: &str) -> Vec<String>
where
    T: TryFrom<&'a str> + Display,
    <T as TryFrom<&'a str>>::Error: Display,
{
    let mut bad = Vec::new();
    for body in bodies(src, tag) {
        if body.contains("{{") || body.contains("[[") {
            continue;
        }
        match T::try_from(body) {
            Ok(v) => {
                let back = v.to_string();
                let tidy = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
                if tidy(&back) != tidy(body) {
                    bad.push(format!("{tag}<{body}> printed back as <{back}>"));
                }
            }
            Err(e) => bad.push(format!("{tag}<{body}>: {e}")),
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
        bad.extend(here(check::<Map>(&src, "affine_map")));
        bad.extend(here(check::<Set>(&src, "affine_set")));
    }
    println!("affine_map {maps}, affine_set {sets}");
    assert!(bad.is_empty(), "{} failures:\n{}", bad.len(), bad.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn a_map_shows_against_operands() {
    let map = Map::try_from("(d0)[s0] -> (d0 + 1, s0 * 2, d0 floordiv 4)").expect("parse");
    let args = [("d0", "%i"), ("s0", "%n")];
    let shown: Vec<String> = map.results.iter().map(|e| e.show(&args).to_string()).collect();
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
    let opt = mlirformat::MlirOpt::upstream();
    let module = opt.parse(mlir_opt, &moremath::ThreadSingle).expect("parse");
    assert_eq!(opt.print(&module, None, &[], &moremath::ThreadSingle).unwrap(), mlir_opt);
}
