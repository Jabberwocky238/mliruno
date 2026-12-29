use super::*;

/// `vinserti128`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vinserti128_rrri",
    asmfmt = "vinserti128 $dst:ymm1, $src1:ymm2, $src2:xmm3, $imm:imm8",
    mcfmt = "VEX.256.66.0F3A.W0(src1) 38 /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Vinserti128Rrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
