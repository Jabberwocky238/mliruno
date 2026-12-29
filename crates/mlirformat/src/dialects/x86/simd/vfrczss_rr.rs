use super::*;

/// `vfrczss`（寄存器、寄存器）
#[mlir::op(
    "x86.vfrczss_rr",
    asmfmt = "vfrczss $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 82 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VfrczssRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
