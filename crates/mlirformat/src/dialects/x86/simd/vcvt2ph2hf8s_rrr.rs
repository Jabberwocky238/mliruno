use super::*;

/// `vcvt2ph2hf8s`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvt2ph2hf8s_rrr",
    asmfmt = "vcvt2ph2hf8s $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vcvt2ph2hf8s $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vcvt2ph2hf8s $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.F2.MAP5.W0(src1) 1B /r(dst, src2) \
        | EVEX.256.F2.MAP5.W0(src1) 1B /r(dst, src2) \
        | EVEX.512.F2.MAP5.W0(src1) 1B /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvt2ph2hf8sRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
