use super::*;

/// `vcvttps2iubs`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttps2iubs_rr",
    asmfmt = "vcvttps2iubs $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttps2iubs $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvttps2iubs $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.128.66.MAP5.W0 6A /r(dst, src1) \
        | EVEX.256.66.MAP5.W0 6A /r(dst, src1) \
        | EVEX.512.66.MAP5.W0 6A /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttps2iubsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
