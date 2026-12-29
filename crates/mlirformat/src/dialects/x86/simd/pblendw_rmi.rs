use super::*;

/// `pblendw`（寄存器、内存、立即数）
#[mlir::op(
    "x86.pblendw_rmi",
    asmfmt = "pblendw $dst:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "66 0F 3A 0E /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PblendwRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
