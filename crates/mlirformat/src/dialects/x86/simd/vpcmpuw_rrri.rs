use super::*;

/// `vpcmpuw`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpcmpuw_rrri",
    asmfmt = "vpcmpuw $dst:k1 {k1}, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vpcmpuw $dst:k1 {k1}, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vpcmpuw $dst:k1 {k1}, $src1:zmm2, $src2:zmm3, $imm:imm8",
    mcfmt = "EVEX.128.66.0F3A.W1(src1) 3E /r(dst, src2) ib(imm) \
        | EVEX.256.66.0F3A.W1(src1) 3E /r(dst, src2) ib(imm) \
        | EVEX.512.66.0F3A.W1(src1) 3E /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpuwRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
