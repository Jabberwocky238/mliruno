use super::*;

/// `pinsrw`（MMX 寄存器、内存、立即数）
#[mlir::op(
    "x86.pinsrw_xmi",
    asmfmt = "pinsrw $dst:mm1, $addr:m16, $imm:imm8",
    mcfmt = "0F C4 /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PinsrwXmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
