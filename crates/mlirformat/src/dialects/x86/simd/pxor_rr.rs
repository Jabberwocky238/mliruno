use super::*;

/// `pxor`（寄存器、寄存器）
#[mlir::op(
    "x86.pxor_rr",
    asmfmt = "pxor $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F EF /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PxorRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
