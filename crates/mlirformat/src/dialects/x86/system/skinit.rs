use super::*;

/// `skinit`（无操作数）
#[mlir::op(
    "x86.skinit",
    asmfmt = "skinit",
    mcfmt = "0F 01 DE"
)]
#[derive(PartialEq)]
pub struct Skinit {
    pub eax: ValueId,
}
