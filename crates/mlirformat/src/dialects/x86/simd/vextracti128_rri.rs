use super::*;

/// `vextracti128`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vextracti128_rri",
    asmfmt = "vextracti128 $dst:xmm1, $src1:ymm2, $imm:imm8",
    mcfmt = "VEX.256.66.0F3A.W0 39 /r(src1, dst) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Vextracti128Rri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
