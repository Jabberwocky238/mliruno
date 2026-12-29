use super::*;

/// `vcvtdq2pd`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtdq2pd_rr",
    asmfmt = "vcvtdq2pd $dst:xmm1, $src1:xmm2 \
        | vcvtdq2pd $dst:ymm1, $src1:xmm2 \
        | vcvtdq2pd $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtdq2pd $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvtdq2pd $dst:zmm1 {k1}{z}, $src1:ymm2",
    mcfmt = "VEX.128.F3.0F.WIG E6 /r(dst, src1) \
        | VEX.256.F3.0F.WIG E6 /r(dst, src1) \
        | EVEX.128.F3.0F.W0 E6 /r(dst, src1) \
        | EVEX.256.F3.0F.W0 E6 /r(dst, src1) \
        | EVEX.512.F3.0F.W0 E6 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtdq2pdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
