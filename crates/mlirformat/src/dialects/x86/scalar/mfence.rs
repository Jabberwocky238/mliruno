use super::*;

/// `mfence`（无操作数）
#[mlir::op(
    "x86.mfence",
    asmfmt = "mfence",
    mcfmt = "0F AE F0"
)]
#[derive(PartialEq)]
pub struct Mfence {}
