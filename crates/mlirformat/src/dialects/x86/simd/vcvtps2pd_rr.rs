use super::*;

/// `vcvtps2pd`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtps2pd_rr",
    asmfmt = "vcvtps2pd $dst:xmm1, $src1:xmm2 \
        | vcvtps2pd $dst:ymm1, $src1:xmm2 \
        | vcvtps2pd $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtps2pd $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvtps2pd $dst:zmm1 {k1}{z}, $src1:ymm2 {sae}",
    mcfmt = "VEX.128.0F.WIG 5A /r(dst, src1) \
        | VEX.256.0F.WIG 5A /r(dst, src1) \
        | EVEX.128.0F.W0 5A /r(dst, src1) \
        | EVEX.256.0F.W0 5A /r(dst, src1) \
        | EVEX.512.0F.W0 5A /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2pdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
