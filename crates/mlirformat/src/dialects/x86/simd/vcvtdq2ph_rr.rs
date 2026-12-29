use super::*;

/// `vcvtdq2ph`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtdq2ph_rr",
    asmfmt = "vcvtdq2ph $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtdq2ph $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vcvtdq2ph $dst:ymm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "EVEX.128.MAP5.W0 5B /r(dst, src1) \
        | EVEX.256.MAP5.W0 5B /r(dst, src1) \
        | EVEX.512.MAP5.W0 5B /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtdq2phRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
