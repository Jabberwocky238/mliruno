use super::*;

/// `vextractf128`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vextractf128_rri",
    asmfmt = "vextractf128 $dst:xmm1, $src1:ymm2, $imm:imm8",
    mcfmt = "VEX.256.66.0F3A.W0 19 /r(src1, dst) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Vextractf128Rri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
