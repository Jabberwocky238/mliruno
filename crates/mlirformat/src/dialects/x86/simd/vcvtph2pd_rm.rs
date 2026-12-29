use super::*;

/// `vcvtph2pd`（寄存器、内存）
#[mlir::op(
    "x86.vcvtph2pd_rm",
    asmfmt = "vcvtph2pd $dst:xmm1 {k1}{z}, $addr:m32/m16bcst \
        | vcvtph2pd $dst:ymm1 {k1}{z}, $addr:m64/m16bcst \
        | vcvtph2pd $dst:zmm1 {k1}{z}, $addr:m128/m16bcst",
    mcfmt = "EVEX.128.MAP5.W0 5A /r(dst, addr) \
        | EVEX.256.MAP5.W0 5A /r(dst, addr) \
        | EVEX.512.MAP5.W0 5A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2pdRm {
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
