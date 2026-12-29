use super::*;

/// `minpd`（寄存器、寄存器）
#[mlir::op(
    "x86.minpd_rr",
    asmfmt = "minpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 5D /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MinpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
