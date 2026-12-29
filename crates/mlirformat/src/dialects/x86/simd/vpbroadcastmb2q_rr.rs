use super::*;

/// `vpbroadcastmb2q`（寄存器、寄存器）
#[mlir::op(
    "x86.vpbroadcastmb2q_rr",
    asmfmt = "vpbroadcastmb2q $dst:xmm1, $src1:k2 \
        | vpbroadcastmb2q $dst:ymm1, $src1:k2 \
        | vpbroadcastmb2q $dst:zmm1, $src1:k2",
    mcfmt = "EVEX.128.F3.0F38.W1 2A /r(dst, src1) \
        | EVEX.256.F3.0F38.W1 2A /r(dst, src1) \
        | EVEX.512.F3.0F38.W1 2A /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vpbroadcastmb2qRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
