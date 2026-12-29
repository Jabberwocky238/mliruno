use super::*;

/// `pminsw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pminsw_xm",
    asmfmt = "pminsw $dst:mm1, $addr:m64",
    mcfmt = "0F EA /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PminswXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
