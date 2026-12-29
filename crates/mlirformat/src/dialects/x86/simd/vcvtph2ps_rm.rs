use super::*;

/// `vcvtph2ps`（寄存器、内存）
#[mlir::op(
    "x86.vcvtph2ps_rm",
    asmfmt = "vcvtph2ps $dst:xmm1, $addr:m64 \
        | vcvtph2ps $dst:ymm1, $addr:m128 \
        | vcvtph2ps $dst:xmm1 {k1}{z}, $addr:m64 \
        | vcvtph2ps $dst:ymm1 {k1}{z}, $addr:m128 \
        | vcvtph2ps $dst:zmm1 {k1}{z}, $addr:m256",
    mcfmt = "VEX.128.66.0F38.W0 13 /r(dst, addr) \
        | VEX.256.66.0F38.W0 13 /r(dst, addr) \
        | EVEX.128.66.0F38.W0 13 /r(dst, addr) \
        | EVEX.256.66.0F38.W0 13 /r(dst, addr) \
        | EVEX.512.66.0F38.W0 13 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2psRm {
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
