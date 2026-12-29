use super::*;

/// `vcvtudq2pd`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtudq2pd_rr",
    asmfmt = "vcvtudq2pd $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtudq2pd $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvtudq2pd $dst:zmm1 {k1}{z}, $src1:ymm2",
    mcfmt = "EVEX.128.F3.0F.W0 7A /r(dst, src1) \
        | EVEX.256.F3.0F.W0 7A /r(dst, src1) \
        | EVEX.512.F3.0F.W0 7A /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtudq2pdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
