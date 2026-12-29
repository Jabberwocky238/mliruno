use super::*;

/// `unpcklpd`（寄存器、寄存器）
#[mlir::op(
    "x86.unpcklpd_rr",
    asmfmt = "unpcklpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 14 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct UnpcklpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
