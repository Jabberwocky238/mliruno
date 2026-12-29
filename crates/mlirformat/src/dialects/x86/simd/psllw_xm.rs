use super::*;

/// `psllw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psllw_xm",
    asmfmt = "psllw $dst:mm1, $addr:m64",
    mcfmt = "0F F1 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsllwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
