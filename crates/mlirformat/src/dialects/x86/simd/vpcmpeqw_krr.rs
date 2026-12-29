use super::*;

/// `vpcmpeqw`（掩码寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpcmpeqw_krr",
    asmfmt = "vpcmpeqw $dst:k1 {k1}, $src1:xmm2, $src2:xmm3 \
        | vpcmpeqw $dst:k1 {k1}, $src1:ymm2, $src2:ymm3 \
        | vpcmpeqw $dst:k1 {k1}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.66.0F.W0(src1) 75 /r(dst, src2) \
        | EVEX.256.66.0F.W0(src1) 75 /r(dst, src2) \
        | EVEX.512.66.0F.W0(src1) 75 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpeqwKrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
