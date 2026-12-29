use super::*;

/// `vpextrq`（内存、寄存器、立即数）
#[mlir::op(
    "x86.vpextrq_mri",
    asmfmt = "vpextrq $addr:m64, $src1:xmm2, $imm:imm8 \
        | vpextrq $addr:m64, $src1:xmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W1 16 /r(src1, addr) ib(imm) \
        | EVEX.128.66.0F3A.W1 16 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpextrqMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
}
