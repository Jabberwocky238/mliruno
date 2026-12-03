//! A `spirv.module` written as GLSL (reading and writing SPIR-V binaries is mlirbytecode's, tested there)

use std::path::{Path, PathBuf};

mod glsl;

/// `tests/spirv_binary/fixtures/<name>`
fn fixtures(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/spirv_binary/fixtures").join(name)
}

/// The workspace corpus's SPIR-V chunks (`tests/corpus/spirv/<name>.in.mlir`), each in generic form
fn corpus_spirv() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus/spirv")
}
