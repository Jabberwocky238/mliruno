use super::*;

/// `aad`（立即数）
#[mlir::op(
    "x86.aad_i",
    asmfmt = "aad $imm:imm8",
    mcfmt = "D5 ib(imm) N.E."
)]
#[derive(PartialEq)]
pub struct AadI {
    pub ax: ValueId,
    pub imm: i64,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
