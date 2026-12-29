use super::*;

/// `vpscatterqq`（内存、寄存器）
#[mlir::op(
    "x86.vpscatterqq_mr",
    asmfmt = "vpscatterqq $addr:vm64x {k1}, $src1:xmm2 \
        | vpscatterqq $addr:vm64y {k1}, $src1:ymm2 \
        | vpscatterqq $addr:vm64z {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W1 A1 /r(src1, addr) \
        | EVEX.256.66.0F38.W1 A1 /r(src1, addr) \
        | EVEX.512.66.0F38.W1 A1 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpscatterqqMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub mask_out: Kreg,
}
