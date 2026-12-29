use super::*;

/// `vpslldq`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vpslldq_rmi",
    asmfmt = "vpslldq $dst:xmm1, $addr:m128, $imm:imm8 \
        | vpslldq $dst:ymm1, $addr:m256, $imm:imm8 \
        | vpslldq $dst:zmm1, $addr:m512, $imm:imm8",
    mcfmt = "EVEX.128.66.0F.W0(dst) 73 /7(addr) ib(imm) \
        | EVEX.256.66.0F.W0(dst) 73 /7(addr) ib(imm) \
        | EVEX.512.66.0F.W0(dst) 73 /7(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpslldqRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
