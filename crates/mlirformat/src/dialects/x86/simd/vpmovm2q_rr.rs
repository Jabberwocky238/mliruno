use super::*;

/// `vpmovm2q`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovm2q_rr",
    asmfmt = "vpmovm2q $dst:xmm1, $src1:k2 \
        | vpmovm2q $dst:ymm1, $src1:k2 \
        | vpmovm2q $dst:zmm1, $src1:k2",
    mcfmt = "EVEX.128.F3.0F38.W1 38 /r(dst, src1) \
        | EVEX.256.F3.0F38.W1 38 /r(dst, src1) \
        | EVEX.512.F3.0F38.W1 38 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vpmovm2qRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
