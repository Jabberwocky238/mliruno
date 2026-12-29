use super::*;

/// `vperm2f128`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vperm2f128_rrri",
    asmfmt = "vperm2f128 $dst:ymm1, $src1:ymm2, $src2:ymm3, $imm:imm8",
    mcfmt = "VEX.256.66.0F3A.W0(src1) 06 /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Vperm2f128Rrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
