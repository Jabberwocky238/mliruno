use super::*;

/// `vcvtudq2ps`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtudq2ps_rr",
    asmfmt = "vcvtudq2ps $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtudq2ps $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvtudq2ps $dst:zmm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "EVEX.128.F2.0F.W0 7A /r(dst, src1) \
        | EVEX.256.F2.0F.W0 7A /r(dst, src1) \
        | EVEX.512.F2.0F.W0 7A /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtudq2psRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
