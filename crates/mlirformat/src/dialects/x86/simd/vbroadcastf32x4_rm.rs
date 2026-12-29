use super::*;

/// `vbroadcastf32x4`（寄存器、内存）
#[mlir::op(
    "x86.vbroadcastf32x4_rm",
    asmfmt = "vbroadcastf32x4 $dst:ymm1 {k1}{z}, $addr:m128 \
        | vbroadcastf32x4 $dst:zmm1 {k1}{z}, $addr:m128",
    mcfmt = "EVEX.256.66.0F38.W0 1A /r(dst, addr) \
        | EVEX.512.66.0F38.W0 1A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbroadcastf32x4Rm {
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
