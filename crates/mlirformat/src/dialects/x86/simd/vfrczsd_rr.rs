use super::*;

/// `vfrczsd`（寄存器、寄存器）
#[mlir::op(
    "x86.vfrczsd_rr",
    asmfmt = "vfrczsd $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 83 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VfrczsdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
