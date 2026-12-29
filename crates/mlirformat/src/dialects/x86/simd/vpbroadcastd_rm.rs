use super::*;

/// `vpbroadcastd`（寄存器、内存）
#[mlir::op(
    "x86.vpbroadcastd_rm",
    asmfmt = "vpbroadcastd $dst:xmm1, $addr:m32 \
        | vpbroadcastd $dst:ymm1, $addr:m32 \
        | vpbroadcastd $dst:xmm1 {k1}{z}, $addr:m32 \
        | vpbroadcastd $dst:ymm1 {k1}{z}, $addr:m32 \
        | vpbroadcastd $dst:zmm1 {k1}{z}, $addr:m32",
    mcfmt = "VEX.128.66.0F38.W0 58 /r(dst, addr) \
        | VEX.256.66.0F38.W0 58 /r(dst, addr) \
        | EVEX.128.66.0F38.W0 58 /r(dst, addr) \
        | EVEX.256.66.0F38.W0 58 /r(dst, addr) \
        | EVEX.512.66.0F38.W0 58 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpbroadcastdRm {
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
