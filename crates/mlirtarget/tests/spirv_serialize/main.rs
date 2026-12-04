//! SPIR-V binaries written as `mlir-translate --serialize-spirv` (23.1.5) writes them

use std::path::{Path, PathBuf};

mod write;

/// `tests/spirv_serialize/fixtures/<name>`
fn fixtures(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/spirv_serialize/fixtures").join(name)
}

/// The workspace corpus's SPIR-V chunks (`tests/corpus/spirv/<name>.in.mlir`), each in generic form
fn corpus_spirv() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus/spirv")
}
