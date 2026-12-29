use super::*;

/// `vpshrdw`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vpshrdw_rrmi",
    asmfmt = "vpshrdw $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128, $imm:imm8 \
        | vpshrdw $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256, $imm:imm8 \
        | vpshrdw $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512, $imm:imm8",
    mcfmt = "EVEX.128.66.0F3A.W1(src1) 72 /r(dst, addr) ib(imm) \
        | EVEX.256.66.0F3A.W1(src1) 72 /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F3A.W1(src1) 72 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpshrdwRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
