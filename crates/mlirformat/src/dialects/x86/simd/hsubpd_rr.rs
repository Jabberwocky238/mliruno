use super::*;

/// `hsubpd`（寄存器、寄存器）
#[mlir::op(
    "x86.hsubpd_rr",
    asmfmt = "hsubpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 7D /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct HsubpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
