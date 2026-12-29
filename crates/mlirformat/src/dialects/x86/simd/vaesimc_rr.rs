use super::*;

/// `vaesimc`（寄存器、寄存器）
#[mlir::op(
    "x86.vaesimc_rr",
    asmfmt = "vaesimc $dst:xmm1, $src1:xmm2",
    mcfmt = "VEX.128.66.0F38.WIG DB /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VaesimcRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
