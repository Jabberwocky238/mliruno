use super::*;

/// `pminuw`（寄存器、寄存器）
#[mlir::op(
    "x86.pminuw_rr",
    asmfmt = "pminuw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 3A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PminuwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
