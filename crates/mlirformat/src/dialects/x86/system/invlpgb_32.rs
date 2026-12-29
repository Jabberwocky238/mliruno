use super::*;

/// `invlpgb`（无操作数）
#[mlir::op(
    "x86.invlpgb",
    asmfmt = "invlpgb",
    mcfmt = "0F 01 FE N.E."
)]
#[derive(PartialEq)]
pub struct Invlpgb32 {
    pub eax: ValueId,
    pub edx: ValueId,
}
