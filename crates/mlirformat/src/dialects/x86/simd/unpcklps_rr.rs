use super::*;

/// `unpcklps`（寄存器、寄存器）
#[mlir::op(
    "x86.unpcklps_rr",
    asmfmt = "unpcklps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 14 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct UnpcklpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
