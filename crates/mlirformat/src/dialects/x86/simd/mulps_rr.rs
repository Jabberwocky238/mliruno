use super::*;

/// `mulps`（寄存器、寄存器）
#[mlir::op(
    "x86.mulps_rr",
    asmfmt = "mulps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 59 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MulpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
