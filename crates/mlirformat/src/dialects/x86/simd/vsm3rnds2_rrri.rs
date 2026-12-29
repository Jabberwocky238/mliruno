use super::*;

/// `vsm3rnds2`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vsm3rnds2_rrri",
    asmfmt = "vsm3rnds2 $dst:xmm1, $src2:xmm2, $src3:xmm3, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0(src2) DE /r({dst, src1}, src3) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Vsm3rnds2Rrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
