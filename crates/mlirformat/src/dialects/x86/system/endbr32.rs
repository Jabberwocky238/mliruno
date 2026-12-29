use super::*;

/// `endbr32`（无操作数）
#[mlir::op(
    "x86.endbr32",
    asmfmt = "endbr32",
    mcfmt = "F3 0F 1E FB"
)]
#[derive(PartialEq)]
pub struct Endbr32 {}
