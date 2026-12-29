use super::*;

/// `pandn`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pandn_xm",
    asmfmt = "pandn $dst:mm1, $addr:m64",
    mcfmt = "0F DF /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PandnXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
