use super::*;

/// `pandn`（寄存器、寄存器）
#[mlir::op(
    "x86.pandn_rr",
    asmfmt = "pandn $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F DF /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PandnRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
