use super::*;

/// `vpabsb`（寄存器、内存）
#[mlir::op(
    "x86.vpabsb_rm",
    asmfmt = "vpabsb $dst:xmm1, $addr:m128 \
        | vpabsb $dst:ymm1, $addr:m256 \
        | vpabsb $dst:xmm1 {k1}{z}, $addr:m128 \
        | vpabsb $dst:ymm1 {k1}{z}, $addr:m256 \
        | vpabsb $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "VEX.128.66.0F38.WIG 1C /r(dst, addr) \
        | VEX.256.66.0F38.WIG 1C /r(dst, addr) \
        | EVEX.128.66.0F38.W0 1C /r(dst, addr) \
        | EVEX.256.66.0F38.W0 1C /r(dst, addr) \
        | EVEX.512.66.0F38.W0 1C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpabsbRm {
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
