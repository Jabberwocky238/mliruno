use super::*;

/// `aesimc`（寄存器、寄存器）
#[mlir::op(
    "x86.aesimc_rr",
    asmfmt = "aesimc $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 DB /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct AesimcRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
