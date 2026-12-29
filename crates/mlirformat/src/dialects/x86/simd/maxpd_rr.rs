use super::*;

/// `maxpd`（寄存器、寄存器）
#[mlir::op(
    "x86.maxpd_rr",
    asmfmt = "maxpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 5F /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MaxpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
