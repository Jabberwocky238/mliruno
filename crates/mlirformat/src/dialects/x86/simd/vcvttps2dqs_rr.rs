use super::*;

/// `vcvttps2dqs`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttps2dqs_rr",
    asmfmt = "vcvttps2dqs $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttps2dqs $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvttps2dqs $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.128.MAP5.W0 6D /r(dst, src1) \
        | EVEX.256.MAP5.W0 6D /r(dst, src1) \
        | EVEX.512.MAP5.W0 6D /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttps2dqsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
