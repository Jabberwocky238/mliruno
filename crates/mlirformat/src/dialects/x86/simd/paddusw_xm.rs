use super::*;

/// `paddusw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.paddusw_xm",
    asmfmt = "paddusw $dst:mm1, $addr:m64",
    mcfmt = "0F DD /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PadduswXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
