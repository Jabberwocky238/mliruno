use super::*;

/// `vcvtudq2ps`（寄存器、内存）
#[mlir::op(
    "x86.vcvtudq2ps_rm",
    asmfmt = "vcvtudq2ps $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvtudq2ps $dst:ymm1 {k1}{z}, $addr:m256/m32bcst \
        | vcvtudq2ps $dst:zmm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.F2.0F.W0 7A /r(dst, addr) \
        | EVEX.256.F2.0F.W0 7A /r(dst, addr) \
        | EVEX.512.F2.0F.W0 7A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtudq2psRm {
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
