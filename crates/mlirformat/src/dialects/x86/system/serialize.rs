use super::*;

/// `serialize`（无操作数）
#[mlir::op(
    "x86.serialize",
    asmfmt = "serialize",
    mcfmt = "0F 01 E8"
)]
#[derive(PartialEq)]
pub struct Serialize {}
