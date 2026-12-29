use super::*;

/// `psubb`（寄存器、寄存器）
#[mlir::op(
    "x86.psubb_rr",
    asmfmt = "psubb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F F8 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
