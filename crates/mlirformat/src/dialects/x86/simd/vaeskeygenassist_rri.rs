use super::*;

/// `vaeskeygenassist`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vaeskeygenassist_rri",
    asmfmt = "vaeskeygenassist $dst:xmm1, $src1:xmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG DF /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VaeskeygenassistRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
