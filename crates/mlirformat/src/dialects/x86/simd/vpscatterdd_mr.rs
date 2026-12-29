use super::*;

/// `vpscatterdd`（内存、寄存器）
#[mlir::op(
    "x86.vpscatterdd_mr",
    asmfmt = "vpscatterdd $addr:vm32x {k1}, $src1:xmm2 \
        | vpscatterdd $addr:vm32y {k1}, $src1:ymm2 \
        | vpscatterdd $addr:vm32z {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W0 A0 /r(src1, addr) \
        | EVEX.256.66.0F38.W0 A0 /r(src1, addr) \
        | EVEX.512.66.0F38.W0 A0 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpscatterddMr {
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
