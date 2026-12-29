use super::*;

/// `orpd`（寄存器、寄存器）
#[mlir::op(
    "x86.orpd_rr",
    asmfmt = "orpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 56 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct OrpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
