use super::*;

/// `vcvtph2w`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtph2w_rr",
    asmfmt = "vcvtph2w $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2w $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvtph2w $dst:zmm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "EVEX.128.66.MAP5.W0 7D /r(dst, src1) \
        | EVEX.256.66.MAP5.W0 7D /r(dst, src1) \
        | EVEX.512.66.MAP5.W0 7D /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2wRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
