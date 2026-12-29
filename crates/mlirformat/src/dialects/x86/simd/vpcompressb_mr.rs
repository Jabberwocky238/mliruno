use super::*;

/// `vpcompressb`（内存、寄存器）
#[mlir::op(
    "x86.vpcompressb_mr",
    asmfmt = "vpcompressb $addr:m128 {k1}, $src1:xmm2 \
        | vpcompressb $addr:m256 {k1}, $src1:ymm2 \
        | vpcompressb $addr:m512 {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W0 63 /r(src1, addr) disp8*1 \
        | EVEX.256.66.0F38.W0 63 /r(src1, addr) disp8*1 \
        | EVEX.512.66.0F38.W0 63 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcompressbMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
