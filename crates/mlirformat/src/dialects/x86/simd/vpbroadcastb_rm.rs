use super::*;

/// `vpbroadcastb`（寄存器、内存）
#[mlir::op(
    "x86.vpbroadcastb_rm",
    asmfmt = "vpbroadcastb $dst:xmm1, $addr:m8 \
        | vpbroadcastb $dst:ymm1, $addr:m8 \
        | vpbroadcastb $dst:xmm1 {k1}{z}, $addr:m8 \
        | vpbroadcastb $dst:ymm1 {k1}{z}, $addr:m8 \
        | vpbroadcastb $dst:zmm1 {k1}{z}, $addr:m8",
    mcfmt = "VEX.128.66.0F38.W0 78 /r(dst, addr) \
        | VEX.256.66.0F38.W0 78 /r(dst, addr) \
        | EVEX.128.66.0F38.W0 78 /r(dst, addr) \
        | EVEX.256.66.0F38.W0 78 /r(dst, addr) \
        | EVEX.512.66.0F38.W0 78 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpbroadcastbRm {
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
