use super::*;

/// `vpcompressq`（内存、寄存器）
#[mlir::op(
    "x86.vpcompressq_mr",
    asmfmt = "vpcompressq $addr:m128 {k1}, $src1:xmm2 \
        | vpcompressq $addr:m256 {k1}, $src1:ymm2 \
        | vpcompressq $addr:m512 {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W1 8B /r(src1, addr) disp8*8 \
        | EVEX.256.66.0F38.W1 8B /r(src1, addr) disp8*8 \
        | EVEX.512.66.0F38.W1 8B /r(src1, addr) disp8*8",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcompressqMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
