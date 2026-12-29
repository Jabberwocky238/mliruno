use super::*;

/// `vpcmpeqq`（掩码寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpcmpeqq_krr",
    asmfmt = "vpcmpeqq $dst:k1 {k1}, $src1:xmm2, $src2:xmm3 \
        | vpcmpeqq $dst:k1 {k1}, $src1:ymm2, $src2:ymm3 \
        | vpcmpeqq $dst:k1 {k1}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.66.0F38.W1(src1) 29 /r(dst, src2) \
        | EVEX.256.66.0F38.W1(src1) 29 /r(dst, src2) \
        | EVEX.512.66.0F38.W1(src1) 29 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpeqqKrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
