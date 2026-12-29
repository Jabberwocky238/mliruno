use super::*;

/// `cmpss`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.cmpss_rri",
    asmfmt = "cmpss $dst:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "F3 0F C2 /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct CmpssRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
