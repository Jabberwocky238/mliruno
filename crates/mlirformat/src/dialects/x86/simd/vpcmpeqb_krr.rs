use super::*;

/// `vpcmpeqb`（掩码寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpcmpeqb_krr",
    asmfmt = "vpcmpeqb $dst:k1 {k1}, $src1:xmm2, $src2:xmm3 \
        | vpcmpeqb $dst:k1 {k1}, $src1:ymm2, $src2:ymm3 \
        | vpcmpeqb $dst:k1 {k1}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.66.0F.W0(src1) 74 /r(dst, src2) \
        | EVEX.256.66.0F.W0(src1) 74 /r(dst, src2) \
        | EVEX.512.66.0F.W0(src1) 74 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpeqbKrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
