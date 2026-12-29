use super::*;

/// `vprolq`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vprolq_rmi",
    asmfmt = "vprolq $dst:xmm1 {k1}{z}, $addr:m128/m64bcst, $imm:imm8 \
        | vprolq $dst:ymm1 {k1}{z}, $addr:m256/m64bcst, $imm:imm8 \
        | vprolq $dst:zmm1 {k1}{z}, $addr:m512/m64bcst, $imm:imm8",
    mcfmt = "EVEX.128.66.0F.W1(dst) 72 /1(addr) ib(imm) \
        | EVEX.256.66.0F.W1(dst) 72 /1(addr) ib(imm) \
        | EVEX.512.66.0F.W1(dst) 72 /1(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VprolqRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
