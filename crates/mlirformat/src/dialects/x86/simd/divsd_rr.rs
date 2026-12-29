use super::*;

/// `divsd`（寄存器、寄存器）
#[mlir::op(
    "x86.divsd_rr",
    asmfmt = "divsd $dst:xmm1, $src2:xmm2",
    mcfmt = "F2 0F 5E /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct DivsdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
