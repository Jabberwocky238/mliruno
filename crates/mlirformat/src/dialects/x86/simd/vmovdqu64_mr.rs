use super::*;

/// `vmovdqu64`（内存、寄存器）
#[mlir::op(
    "x86.vmovdqu64_mr",
    asmfmt = "vmovdqu64 $addr:m128 {k1}, $src1:xmm2 \
        | vmovdqu64 $addr:m256 {k1}, $src1:ymm2 \
        | vmovdqu64 $addr:m512 {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F.W1 7F /r(src1, addr) \
        | EVEX.256.F3.0F.W1 7F /r(src1, addr) \
        | EVEX.512.F3.0F.W1 7F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vmovdqu64Mr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
