use super::*;

/// `andpd`（寄存器、寄存器）
#[mlir::op(
    "x86.andpd_rr",
    asmfmt = "andpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 54 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AndpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
