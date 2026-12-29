use super::*;

/// `vcvtph2pd`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtph2pd_rr",
    asmfmt = "vcvtph2pd $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2pd $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2pd $dst:zmm1 {k1}{z}, $src1:xmm2 {sae}",
    mcfmt = "EVEX.128.MAP5.W0 5A /r(dst, src1) \
        | EVEX.256.MAP5.W0 5A /r(dst, src1) \
        | EVEX.512.MAP5.W0 5A /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2pdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
