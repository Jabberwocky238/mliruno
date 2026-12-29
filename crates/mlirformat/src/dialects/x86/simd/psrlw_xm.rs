use super::*;

/// `psrlw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psrlw_xm",
    asmfmt = "psrlw $dst:mm1, $addr:m64",
    mcfmt = "0F D1 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsrlwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
