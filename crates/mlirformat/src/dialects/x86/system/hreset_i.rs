use super::*;

/// `hreset`（立即数）
#[mlir::op(
    "x86.hreset_i",
    asmfmt = "hreset $imm:imm8",
    mcfmt = "F3 0F 3A F0 C0 ib(imm)"
)]
#[derive(PartialEq)]
pub struct HresetI {
    pub eax: ValueId,
    pub imm: i64,
}
