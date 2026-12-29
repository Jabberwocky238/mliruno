use super::*;

/// `vpbroadcastmw2d`（寄存器、寄存器）
#[mlir::op(
    "x86.vpbroadcastmw2d_rr",
    asmfmt = "vpbroadcastmw2d $dst:xmm1, $src1:k2 \
        | vpbroadcastmw2d $dst:ymm1, $src1:k2 \
        | vpbroadcastmw2d $dst:zmm1, $src1:k2",
    mcfmt = "EVEX.128.F3.0F38.W0 3A /r(dst, src1) \
        | EVEX.256.F3.0F38.W0 3A /r(dst, src1) \
        | EVEX.512.F3.0F38.W0 3A /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vpbroadcastmw2dRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
