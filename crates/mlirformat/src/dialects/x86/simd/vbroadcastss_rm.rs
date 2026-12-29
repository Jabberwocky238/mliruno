use super::*;

/// `vbroadcastss`（寄存器、内存）
#[mlir::op(
    "x86.vbroadcastss_rm",
    asmfmt = "vbroadcastss $dst:xmm1, $addr:m32 \
        | vbroadcastss $dst:ymm1, $addr:m32 \
        | vbroadcastss $dst:xmm1 {k1}{z}, $addr:m32 \
        | vbroadcastss $dst:ymm1 {k1}{z}, $addr:m32 \
        | vbroadcastss $dst:zmm1 {k1}{z}, $addr:m32",
    mcfmt = "VEX.128.66.0F38.W0 18 /r(dst, addr) \
        | VEX.256.66.0F38.W0 18 /r(dst, addr) \
        | EVEX.128.66.0F38.W0 18 /r(dst, addr) \
        | EVEX.256.66.0F38.W0 18 /r(dst, addr) \
        | EVEX.512.66.0F38.W0 18 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VbroadcastssRm {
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
