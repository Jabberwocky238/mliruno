//! P3A-3: every `.ll` of the corpus (`scripts/ll_corpus.sh`: clang's output for each tests/e2e
//! program, every target, -O0 and -O2) reads; written and read back, it is the same module and
//! prints the same. Run with MLIRLLVM_LL_CORPUS set to the corpus directory.

use std::path::{Path, PathBuf};

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let p = e.unwrap().path();
        if p.is_dir() {
            files(&p, out);
        } else if p.extension().is_some_and(|x| x == "ll") {
            out.push(p);
        }
    }
}

#[test]
#[ignore = "needs the corpus: MLIRLLVM_LL_CORPUS=target/accept/ll-corpus (scripts/ll_corpus.sh)"]
fn every_file_reads_and_writes_back() {
    let dir = std::env::var("MLIRLLVM_LL_CORPUS").expect("MLIRLLVM_LL_CORPUS: the directory scripts/ll_corpus.sh wrote");
    let mut all = Vec::new();
    files(Path::new(&dir), &mut all);
    all.sort();
    assert!(!all.is_empty(), "no .ll under {dir}");
    let mut bad = Vec::new();
    for p in &all {
        let src = std::fs::read_to_string(p).unwrap();
        let r = mlirllvm::ir::parse(&src).map_err(|e| format!("read: {e}")).and_then(|m| {
            let text = m.to_string();
            let again = mlirllvm::ir::parse(&text).map_err(|e| format!("read back: {e}"))?;
            if again.to_string() != text {
                return Err(String::from("written again differently"));
            }
            if again != m {
                return Err(String::from("read back as another module"));
            }
            Ok(())
        });
        if let Err(e) = r {
            bad.push(format!("{}: {e}", p.display()));
        }
    }
    println!("ll corpus: {} files, {} read and written back", all.len(), all.len() - bad.len());
    assert!(bad.is_empty(), "{} of {} files:\n{}", bad.len(), all.len(), bad.join("\n"));
}
