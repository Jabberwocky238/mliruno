use super::*;

/// `vcvtuqq2pd`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtuqq2pd_rr",
    asmfmt = "vcvtuqq2pd $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtuqq2pd $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvtuqq2pd $dst:zmm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "EVEX.128.F3.0F.W1 7A /r(dst, src1) \
        | EVEX.256.F3.0F.W1 7A /r(dst, src1) \
        | EVEX.512.F3.0F.W1 7A /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtuqq2pdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
