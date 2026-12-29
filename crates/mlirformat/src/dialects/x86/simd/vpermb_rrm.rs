use super::*;

/// `vpermb`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpermb_rrm",
    asmfmt = "vpermb $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128 \
        | vpermb $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256 \
        | vpermb $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512",
    mcfmt = "EVEX.128.66.0F38.W0(src1) 8D /r(dst, addr) \
        | EVEX.256.66.0F38.W0(src1) 8D /r(dst, addr) \
        | EVEX.512.66.0F38.W0(src1) 8D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpermbRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
