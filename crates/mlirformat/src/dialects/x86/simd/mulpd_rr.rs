use super::*;

/// `mulpd`（寄存器、寄存器）
#[mlir::op(
    "x86.mulpd_rr",
    asmfmt = "mulpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 59 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MulpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
