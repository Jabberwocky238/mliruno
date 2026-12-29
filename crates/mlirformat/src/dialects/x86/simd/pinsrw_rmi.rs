use super::*;

/// `pinsrw`（寄存器、内存、立即数）
#[mlir::op(
    "x86.pinsrw_rmi",
    asmfmt = "pinsrw $dst:xmm1, $addr:m16, $imm:imm8",
    mcfmt = "66 0F C4 /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PinsrwRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
