use super::*;

/// `vpmovm2d`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovm2d_rr",
    asmfmt = "vpmovm2d $dst:xmm1, $src1:k2 \
        | vpmovm2d $dst:ymm1, $src1:k2 \
        | vpmovm2d $dst:zmm1, $src1:k2",
    mcfmt = "EVEX.128.F3.0F38.W0 38 /r(dst, src1) \
        | EVEX.256.F3.0F38.W0 38 /r(dst, src1) \
        | EVEX.512.F3.0F38.W0 38 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vpmovm2dRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
