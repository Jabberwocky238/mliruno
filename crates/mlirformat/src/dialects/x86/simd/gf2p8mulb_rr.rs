use super::*;

/// `gf2p8mulb`（寄存器、寄存器）
#[mlir::op(
    "x86.gf2p8mulb_rr",
    asmfmt = "gf2p8mulb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 CF /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Gf2p8mulbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
