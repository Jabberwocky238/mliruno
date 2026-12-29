use super::*;

/// `vp2intersectq`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vp2intersectq_rrr",
    asmfmt = "vp2intersectq $dst:k1, $src1:xmm2, $src2:xmm3 \
        | vp2intersectq $dst:k1, $src1:ymm2, $src2:ymm3 \
        | vp2intersectq $dst:k1, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.F2.0F38.W1(src1) 68 /r({dst, dst2}, src2) \
        | EVEX.256.F2.0F38.W1(src1) 68 /r({dst, dst2}, src2) \
        | EVEX.512.F2.0F38.W1(src1) 68 /r({dst, dst2}, src2)"
)]
#[derive(PartialEq)]
pub struct Vp2intersectqRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
    #[dtype]
    pub dst2: Kreg,
}
