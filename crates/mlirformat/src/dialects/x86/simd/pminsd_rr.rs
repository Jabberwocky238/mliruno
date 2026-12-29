use super::*;

/// `pminsd`（寄存器、寄存器）
#[mlir::op(
    "x86.pminsd_rr",
    asmfmt = "pminsd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 39 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PminsdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
