use super::*;

/// `cvtps2pd`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtps2pd_rr",
    asmfmt = "cvtps2pd $dst:xmm1, $src1:xmm2",
    mcfmt = "0F 5A /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvtps2pdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
