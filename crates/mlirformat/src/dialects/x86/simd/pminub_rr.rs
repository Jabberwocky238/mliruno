use super::*;

/// `pminub`（寄存器、寄存器）
#[mlir::op(
    "x86.pminub_rr",
    asmfmt = "pminub $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F DA /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PminubRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
