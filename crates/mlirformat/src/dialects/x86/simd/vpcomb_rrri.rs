use super::*;

/// `vpcomb`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpcomb_rrri",
    asmfmt = "vpcomb $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8",
    mcfmt = "XOP.128.08.W0(src1) CC /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpcombRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
