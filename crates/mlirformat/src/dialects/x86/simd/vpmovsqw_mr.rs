use super::*;

/// `vpmovsqw`（内存、寄存器）
#[mlir::op(
    "x86.vpmovsqw_mr",
    asmfmt = "vpmovsqw $addr:m32 {k1}, $src1:xmm2 \
        | vpmovsqw $addr:m64 {k1}, $src1:ymm2 \
        | vpmovsqw $addr:m128 {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F38.W0 24 /r(src1, addr) \
        | EVEX.256.F3.0F38.W0 24 /r(src1, addr) \
        | EVEX.512.F3.0F38.W0 24 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovsqwMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
