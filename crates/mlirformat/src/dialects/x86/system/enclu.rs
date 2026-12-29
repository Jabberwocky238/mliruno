use super::*;

/// `enclu`（无操作数）
#[mlir::op(
    "x86.enclu",
    asmfmt = "enclu",
    mcfmt = "0F 01 D7"
)]
#[derive(PartialEq)]
pub struct Enclu {}
