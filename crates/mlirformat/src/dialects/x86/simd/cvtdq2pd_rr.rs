use super::*;

/// `cvtdq2pd`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtdq2pd_rr",
    asmfmt = "cvtdq2pd $dst:xmm1, $src1:xmm2",
    mcfmt = "F3 0F E6 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvtdq2pdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
