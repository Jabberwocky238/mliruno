use super::*;

/// `vphadduwd`（寄存器、寄存器）
#[mlir::op(
    "x86.vphadduwd_rr",
    asmfmt = "vphadduwd $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 D6 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphadduwdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
