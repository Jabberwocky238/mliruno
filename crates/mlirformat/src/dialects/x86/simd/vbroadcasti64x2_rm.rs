use super::*;

/// `vbroadcasti64x2`（寄存器、内存）
#[mlir::op(
    "x86.vbroadcasti64x2_rm",
    asmfmt = "vbroadcasti64x2 $dst:ymm1 {k1}{z}, $addr:m128 \
        | vbroadcasti64x2 $dst:zmm1 {k1}{z}, $addr:m128",
    mcfmt = "EVEX.256.66.0F38.W1 5A /r(dst, addr) \
        | EVEX.512.66.0F38.W1 5A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbroadcasti64x2Rm {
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
