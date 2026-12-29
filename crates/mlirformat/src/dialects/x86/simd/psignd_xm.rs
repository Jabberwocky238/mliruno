use super::*;

/// `psignd`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psignd_xm",
    asmfmt = "psignd $dst:mm1, $addr:m64",
    mcfmt = "0F 38 0A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsigndXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
