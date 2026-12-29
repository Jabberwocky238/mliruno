use super::*;

/// `divpd`（寄存器、寄存器）
#[mlir::op(
    "x86.divpd_rr",
    asmfmt = "divpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 5E /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct DivpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
