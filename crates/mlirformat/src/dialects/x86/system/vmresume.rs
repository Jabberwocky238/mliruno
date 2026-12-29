use super::*;

/// `vmresume`（无操作数）
#[mlir::op(
    "x86.vmresume",
    asmfmt = "vmresume",
    mcfmt = "0F 01 C3"
)]
#[derive(PartialEq)]
pub struct Vmresume {}
