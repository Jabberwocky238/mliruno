use super::*;

/// `addss`（寄存器、寄存器）
#[mlir::op(
    "x86.addss_rr",
    asmfmt = "addss $dst:xmm1, $src2:xmm2",
    mcfmt = "F3 0F 58 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AddssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
