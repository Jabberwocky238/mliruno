//! SPIR-V: reading, writing and reading then writing as `mlir-translate` does, and writing as GLSL

use std::path::{Path, PathBuf};

#[path = "../common/mod.rs"]
mod common;
mod read;
mod roundtrip;
mod write;

/// `tests/spirv/fixtures/<name>`
fn fixtures(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/spirv/fixtures").join(name)
}

/// The workspace corpus's SPIR-V chunks (`tests/corpus/spirv/<name>.in.mlir`), each in generic form
fn corpus_spirv() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus/spirv")
}
