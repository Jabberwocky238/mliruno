use super::*;

/// `vcvtps2dq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtps2dq_rr",
    asmfmt = "vcvtps2dq $dst:xmm1, $src1:xmm2 \
        | vcvtps2dq $dst:ymm1, $src1:ymm2 \
        | vcvtps2dq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtps2dq $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvtps2dq $dst:zmm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "VEX.128.66.0F.WIG 5B /r(dst, src1) \
        | VEX.256.66.0F.WIG 5B /r(dst, src1) \
        | EVEX.128.66.0F.W0 5B /r(dst, src1) \
        | EVEX.256.66.0F.W0 5B /r(dst, src1) \
        | EVEX.512.66.0F.W0 5B /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2dqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
