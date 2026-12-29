use super::*;

/// `clzero`（无操作数）
#[mlir::op(
    "x86.clzero",
    asmfmt = "clzero",
    mcfmt = "0F 01 FC N.E."
)]
#[derive(PartialEq)]
pub struct Clzero32 {
    pub eax: ValueId,
}
