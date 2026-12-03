mod common;

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use common::Fixtures;
use mlirformat::spirv_types::SpirvType;
use mlirformat::{MlirOpt, Parser, Type};

#[test]
fn spirv_types_print_as_mlir_opt() {
    let opt = MlirOpt::new();
    let mut seen = BTreeSet::new();
    let mut bad = Vec::new();
    // Every input and output: this crate's, each run's and Vulkan test's input where the corpus
    // holds it, and the corpus's SPIR-V chunks
    let listed = |dir: PathBuf| fs::read_dir(dir).unwrap().map(|e| e.unwrap().path());
    let mut paths: BTreeSet<PathBuf> = listed(Fixtures::dir()).filter(|p| [".in.mlir", ".out.mlir", ".generic.mlir"].iter().any(|x| p.to_string_lossy().ends_with(x))).collect();
    let stems = listed(Fixtures::dir()).filter_map(|p| Some(p.file_name()?.to_str()?.strip_suffix(".args").or_else(|| p.file_name()?.to_str()?.strip_suffix(".check"))?.to_owned()));
    paths.extend(stems.collect::<Vec<_>>().iter().map(|s| Fixtures::input(s)));
    paths.extend(listed(Fixtures::corpus().join("spirv")));
    for path in paths {
        let text = fs::read_to_string(&path).unwrap();
        for (at, _) in text.match_indices("!spirv.") {
            let mut p = Parser::new(&text[at..], &opt);
            let Ok(ty) = p.ty() else { continue };
            let src = &text[at..at + p.pos()];
            if !seen.insert(src.to_owned()) {
                continue;
            }
            match SpirvType::try_from(&ty) {
                Ok(s) => {
                    let back = format!("{}", Type::from(s));
                    if back != src {
                        bad.push(format!("{src} prints {back}"));
                    }
                }
                Err(()) => bad.push(format!("{src} does not read")),
            }
        }
    }
    eprintln!("{} distinct spirv types, {} differ", seen.len(), bad.len());
    for b in bad.iter().take(20) {
        eprintln!("  {b}");
    }
    assert!(bad.is_empty());
}
