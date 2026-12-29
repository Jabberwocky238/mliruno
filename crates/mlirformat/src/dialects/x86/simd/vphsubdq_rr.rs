use super::*;

/// `vphsubdq`（寄存器、寄存器）
#[mlir::op(
    "x86.vphsubdq_rr",
    asmfmt = "vphsubdq $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 E3 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphsubdqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
