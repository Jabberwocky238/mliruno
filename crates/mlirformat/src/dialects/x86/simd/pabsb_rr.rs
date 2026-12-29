use super::*;

/// `pabsb`（寄存器、寄存器）
#[mlir::op(
    "x86.pabsb_rr",
    asmfmt = "pabsb $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 1C /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PabsbRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
