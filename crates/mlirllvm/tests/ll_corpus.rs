//! P3A-3: every `.ll` of the corpus (`scripts/accept/ll_corpus.sh`: clang's output for each tests/e2e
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
#[ignore = "needs the corpus: MLIRLLVM_LL_CORPUS=target/accept/ll-corpus (scripts/accept/ll_corpus.sh)"]
fn every_file_reads_and_writes_back() {
    let dir = std::env::var("MLIRLLVM_LL_CORPUS").expect("MLIRLLVM_LL_CORPUS: the directory scripts/accept/ll_corpus.sh wrote");
    let mut all = Vec::new();
    files(Path::new(&dir), &mut all);
    all.sort();
    assert!(!all.is_empty(), "no .ll under {dir}");
    let mut bad = Vec::new();
    for p in &all {
        let src = std::fs::read_to_string(p).unwrap();
        let r = mlirllvm::parse(&src).map_err(|e| format!("read: {e}")).and_then(|m| {
            let text = m.to_string();
            let again = mlirllvm::parse(&text).map_err(|e| format!("read back: {e}"))?;
            if again.to_string() != text {
                return Err(String::from("written again differently"));
            }
            // the writer leaves out the named types nothing uses, as LLVM's AsmWriter does (a
            // typed-pointer `%struct.T*` reads as `ptr`, leaving `%struct.T` unused): the module
            // read back is the one read less those
            let mut m = m;
            m.types.retain(|(n, _)| again.types.iter().any(|(k, _)| k == n));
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

/// What `object`'s targets give the legalizer, by the corpus's directory names (`<format>-<arch>`);
/// AArch64 with its NEON vectors kept (what `-O1` and up select).
fn legal(dir: &str) -> Option<mlirllvm::Legal> {
    use mlirllvm::{Legal, Pairs, VaList};
    let (format, arch) = dir.split_once('-')?;
    let (bits, va_list, pairs) = match (format, arch) {
        ("elf" | "macho", "x86_64") => (64, VaList::Struct { size: 24 }, Pairs::None),
        ("elf", "aarch64") => (64, VaList::Struct { size: 32 }, Pairs::None),
        ("macho", "arm64") => (64, VaList::Pointer { slot: 8, max_align: 8 }, Pairs::None),
        ("elf", "mips64el") => (64, VaList::Pointer { slot: 8, max_align: 16 }, Pairs::All),
        ("elf", "i686") => (32, VaList::Pointer { slot: 4, max_align: 4 }, Pairs::None),
        ("elf", "mipsel") => (32, VaList::Pointer { slot: 4, max_align: 8 }, Pairs::All),
        ("elf", "riscv32") => (32, VaList::Pointer { slot: 4, max_align: 8 }, Pairs::Variadic),
        _ => return None,
    };
    let aarch64 = matches!(arch, "aarch64" | "arm64");
    Some(Legal { ptr_bits: bits, reg_bits: bits, soft_float: arch == "riscv32", va_list, pairs, promote: arch != "arm64", pack_v2f32: arch == "x86_64", fma: aarch64, hw_math: aarch64, vectors: aarch64, strict_align: matches!(arch, "mipsel" | "mips64el" | "riscv32") })
}

#[test]
#[ignore = "needs the corpus: MLIRLLVM_LL_CORPUS=target/accept/ll-corpus (scripts/accept/ll_corpus.sh)"]
fn every_file_legalizes_for_its_target() {
    let dir = std::env::var("MLIRLLVM_LL_CORPUS").expect("MLIRLLVM_LL_CORPUS: the directory scripts/accept/ll_corpus.sh wrote");
    let mut all = Vec::new();
    files(Path::new(&dir), &mut all);
    all.sort();
    let intrinsics = mlirllvm::Intrinsics::builtin();
    let mut bad = Vec::new();
    let mut functions = 0;
    for p in &all {
        let target = p.parent().and_then(|d| d.file_name()).and_then(|d| d.to_str()).unwrap_or("");
        let Some(legal) = legal(target) else { continue };
        // C++ exceptions (`invoke`, `landingpad`, `llvm.eh.*`) are not compiled yet, as M3 leaves them out
        if p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("exceptions.")) {
            continue;
        }
        let src = std::fs::read_to_string(p).unwrap();
        let r = mlirllvm::parse(&src).map_err(|e| format!("read: {e}")).and_then(|mut m| {
            intrinsics.check(&mut m).map_err(|e| format!("check: {e}"))?;
            intrinsics.lower(&mut m, &legal).map_err(|e| format!("intrinsics: {e}"))?;
            let fs = mlirllvm::legalize(&m, &legal, &intrinsics).map_err(|e| format!("legalize: {e}"))?;
            functions += fs.len();
            Ok(())
        });
        if let Err(e) = r {
            bad.push(format!("{}: {e}", p.display()));
        }
    }
    println!("ll corpus: {} files, {} legalized ({functions} functions)", all.len(), all.len() - bad.len());
    assert!(bad.is_empty(), "{} of {} files:\n{}", bad.len(), all.len(), bad.join("\n"));
}
