use super::*;

/// `vcvttph2qq`（寄存器、内存）
#[mlir::op(
    "x86.vcvttph2qq_rm",
    asmfmt = "vcvttph2qq $dst:xmm1 {k1}{z}, $addr:m32/m16bcst \
        | vcvttph2qq $dst:ymm1 {k1}{z}, $addr:m64/m16bcst \
        | vcvttph2qq $dst:zmm1 {k1}{z}, $addr:m128/m16bcst",
    mcfmt = "EVEX.128.66.MAP5.W0 7A /r(dst, addr) \
        | EVEX.256.66.MAP5.W0 7A /r(dst, addr) \
        | EVEX.512.66.MAP5.W0 7A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttph2qqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
