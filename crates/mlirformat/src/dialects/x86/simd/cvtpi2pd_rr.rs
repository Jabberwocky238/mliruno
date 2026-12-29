use super::*;

/// `cvtpi2pd`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtpi2pd_rr",
    asmfmt = "cvtpi2pd $dst:xmm1, $src1:mm2",
    mcfmt = "66 0F 2A /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvtpi2pdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
