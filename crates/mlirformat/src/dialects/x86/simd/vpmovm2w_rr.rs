use super::*;

/// `vpmovm2w`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovm2w_rr",
    asmfmt = "vpmovm2w $dst:xmm1, $src1:k2 \
        | vpmovm2w $dst:ymm1, $src1:k2 \
        | vpmovm2w $dst:zmm1, $src1:k2",
    mcfmt = "EVEX.128.F3.0F38.W1 28 /r(dst, src1) \
        | EVEX.256.F3.0F38.W1 28 /r(dst, src1) \
        | EVEX.512.F3.0F38.W1 28 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vpmovm2wRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
