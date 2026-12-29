use super::*;

/// `aam`（立即数）
#[mlir::op(
    "x86.aam_i",
    asmfmt = "aam $imm:imm8",
    mcfmt = "D4 ib(imm) N.E."
)]
#[derive(PartialEq)]
pub struct AamI {
    pub al: ValueId,
    pub imm: i64,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
