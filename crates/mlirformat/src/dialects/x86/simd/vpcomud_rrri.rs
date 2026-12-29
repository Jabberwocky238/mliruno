use super::*;

/// `vpcomud`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpcomud_rrri",
    asmfmt = "vpcomud $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8",
    mcfmt = "XOP.128.08.W0(src1) EE /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpcomudRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
