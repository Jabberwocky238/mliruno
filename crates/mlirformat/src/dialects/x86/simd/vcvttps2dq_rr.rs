use super::*;

/// `vcvttps2dq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttps2dq_rr",
    asmfmt = "vcvttps2dq $dst:xmm1, $src1:xmm2 \
        | vcvttps2dq $dst:ymm1, $src1:ymm2 \
        | vcvttps2dq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttps2dq $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvttps2dq $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "VEX.128.F3.0F.WIG 5B /r(dst, src1) \
        | VEX.256.F3.0F.WIG 5B /r(dst, src1) \
        | EVEX.128.F3.0F.W0 5B /r(dst, src1) \
        | EVEX.256.F3.0F.W0 5B /r(dst, src1) \
        | EVEX.512.F3.0F.W0 5B /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttps2dqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
