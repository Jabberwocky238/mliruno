use super::*;

/// `endbr64`（无操作数）
#[mlir::op(
    "x86.endbr64",
    asmfmt = "endbr64",
    mcfmt = "F3 0F 1E FA"
)]
#[derive(PartialEq)]
pub struct Endbr64 {}
