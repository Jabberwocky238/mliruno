use super::*;

/// `vcvttbf162ibs`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttbf162ibs_rr",
    asmfmt = "vcvttbf162ibs $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttbf162ibs $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvttbf162ibs $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.F2.MAP5.W0 68 /r(dst, src1) \
        | EVEX.256.F2.MAP5.W0 68 /r(dst, src1) \
        | EVEX.512.F2.MAP5.W0 68 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttbf162ibsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
