use super::*;

/// `psrlq`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psrlq_xm",
    asmfmt = "psrlq $dst:mm1, $addr:m64",
    mcfmt = "0F D3 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsrlqXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
