use super::*;

/// `std`（无操作数）
#[mlir::op(
    "x86.std",
    asmfmt = "std",
    mcfmt = "FD"
)]
#[derive(PartialEq)]
pub struct Std {}
