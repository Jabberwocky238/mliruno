use super::*;

/// `pinsrq`（寄存器、内存、立即数）
#[mlir::op(
    "x86.pinsrq_rmi",
    asmfmt = "pinsrq $dst:xmm1, $addr:m64, $imm:imm8",
    mcfmt = "66 REX.W 0F 3A 22 /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PinsrqRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
