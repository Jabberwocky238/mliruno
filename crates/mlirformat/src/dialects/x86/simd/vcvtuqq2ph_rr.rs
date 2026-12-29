use super::*;

/// `vcvtuqq2ph`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtuqq2ph_rr",
    asmfmt = "vcvtuqq2ph $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtuqq2ph $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vcvtuqq2ph $dst:xmm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "EVEX.128.F2.MAP5.W1 7A /r(dst, src1) \
        | EVEX.256.F2.MAP5.W1 7A /r(dst, src1) \
        | EVEX.512.F2.MAP5.W1 7A /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtuqq2phRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
