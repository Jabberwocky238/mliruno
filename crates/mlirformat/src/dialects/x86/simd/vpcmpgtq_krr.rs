use super::*;

/// `vpcmpgtq`（掩码寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpcmpgtq_krr",
    asmfmt = "vpcmpgtq $dst:k1 {k1}, $src1:xmm2, $src2:xmm3 \
        | vpcmpgtq $dst:k1 {k1}, $src1:ymm2, $src2:ymm3 \
        | vpcmpgtq $dst:k1 {k1}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.66.0F38.W1(src1) 37 /r(dst, src2) \
        | EVEX.256.66.0F38.W1(src1) 37 /r(dst, src2) \
        | EVEX.512.66.0F38.W1(src1) 37 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpgtqKrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
