use super::*;

/// `cvtdq2ps`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtdq2ps_rr",
    asmfmt = "cvtdq2ps $dst:xmm1, $src1:xmm2",
    mcfmt = "0F 5B /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvtdq2psRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
