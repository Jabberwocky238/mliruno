//! LLVM IR read into the llvm dialect: every `.ll` under `$LLVMIR_DIR` (clang's output for the
//! acceptance corpus, `scripts/accept/m2.sh` makes it) imports, and the MLIR it becomes parses.

use mlirbytecode::LlvmIrFormat;

#[test]
fn imports() {
    let Ok(dir) = std::env::var("LLVMIR_DIR") else {
        eprintln!("LLVMIR_DIR not set, skipped");
        return;
    };
    let fmt = LlvmIrFormat::default();
    let mut bad = Vec::new();
    let mut n = 0;
    let mut paths: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "ll")).collect();
    paths.sort();
    for p in paths {
        n += 1;
        let src = std::fs::read_to_string(&p).unwrap();
        if let Err(e) = fmt.read_source(&src) {
            bad.push(format!("{}: {}", p.display(), e.0));
            if std::env::var("LLVMIR_DUMP").is_ok() {
                if let Ok(t) = LlvmIrFormat::to_mlir(&src) {
                    std::fs::write(p.with_extension("mlir"), t).unwrap();
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} of {n} do not import:\n{}", bad.len(), bad.join("\n"));
}
