use super::*;

/// `vcvthf82ph`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvthf82ph_rr",
    asmfmt = "vcvthf82ph $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvthf82ph $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvthf82ph $dst:zmm1 {k1}{z}, $src1:ymm2",
    mcfmt = "EVEX.128.F2.MAP5.W0 1E /r(dst, src1) \
        | EVEX.256.F2.MAP5.W0 1E /r(dst, src1) \
        | EVEX.512.F2.MAP5.W0 1E /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvthf82phRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
