use super::*;

/// `vcvtdq2ps`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtdq2ps_rr",
    asmfmt = "vcvtdq2ps $dst:xmm1, $src1:xmm2 \
        | vcvtdq2ps $dst:ymm1, $src1:ymm2 \
        | vcvtdq2ps $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtdq2ps $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvtdq2ps $dst:zmm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "VEX.128.0F.WIG 5B /r(dst, src1) \
        | VEX.256.0F.WIG 5B /r(dst, src1) \
        | EVEX.128.0F.W0 5B /r(dst, src1) \
        | EVEX.256.0F.W0 5B /r(dst, src1) \
        | EVEX.512.0F.W0 5B /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtdq2psRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
