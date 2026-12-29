use super::*;

/// `vpcomuq`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpcomuq_rrri",
    asmfmt = "vpcomuq $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8",
    mcfmt = "XOP.128.08.W0(src1) EF /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpcomuqRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
