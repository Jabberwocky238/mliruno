use super::*;

/// `vpcompressw`（内存、寄存器）
#[mlir::op(
    "x86.vpcompressw_mr",
    asmfmt = "vpcompressw $addr:m128 {k1}, $src1:xmm2 \
        | vpcompressw $addr:m256 {k1}, $src1:ymm2 \
        | vpcompressw $addr:m512 {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W1 63 /r(src1, addr) disp8*2 \
        | EVEX.256.66.0F38.W1 63 /r(src1, addr) disp8*2 \
        | EVEX.512.66.0F38.W1 63 /r(src1, addr) disp8*2",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcompresswMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
