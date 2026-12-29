use super::*;

/// `mulsd`（寄存器、寄存器）
#[mlir::op(
    "x86.mulsd_rr",
    asmfmt = "mulsd $dst:xmm1, $src2:xmm2",
    mcfmt = "F2 0F 59 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MulsdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
