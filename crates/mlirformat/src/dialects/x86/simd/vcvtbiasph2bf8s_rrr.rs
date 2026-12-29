use super::*;

/// `vcvtbiasph2bf8s`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtbiasph2bf8s_rrr",
    asmfmt = "vcvtbiasph2bf8s $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vcvtbiasph2bf8s $dst:xmm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vcvtbiasph2bf8s $dst:ymm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.MAP5.W0(src1) 74 /r(dst, src2) \
        | EVEX.256.MAP5.W0(src1) 74 /r(dst, src2) \
        | EVEX.512.MAP5.W0(src1) 74 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtbiasph2bf8sRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
