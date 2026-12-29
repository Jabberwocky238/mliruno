use super::*;

/// `pshufw`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pshufw_rri",
    asmfmt = "pshufw $dst:mm1, $src1:mm2, $imm:imm8",
    mcfmt = "0F 70 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PshufwRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
