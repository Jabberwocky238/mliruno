use super::*;

/// `pclmulqdq`（寄存器、内存、立即数）
#[mlir::op(
    "x86.pclmulqdq_rmi",
    asmfmt = "pclmulqdq $dst:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "66 0F 3A 44 /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PclmulqdqRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
