use super::*;

/// `vpcmpub`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vpcmpub_rrmi",
    asmfmt = "vpcmpub $dst:k1 {k1}, $src1:xmm2, $addr:m128, $imm:imm8 \
        | vpcmpub $dst:k1 {k1}, $src1:ymm2, $addr:m256, $imm:imm8 \
        | vpcmpub $dst:k1 {k1}, $src1:zmm2, $addr:m512, $imm:imm8",
    mcfmt = "EVEX.128.66.0F3A.W0(src1) 3E /r(dst, addr) ib(imm) \
        | EVEX.256.66.0F3A.W0(src1) 3E /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F3A.W0(src1) 3E /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpubRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
