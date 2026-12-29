use super::*;

/// `por`（MMX 寄存器、内存）
#[mlir::op(
    "x86.por_xm",
    asmfmt = "por $dst:mm1, $addr:m64",
    mcfmt = "0F EB /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PorXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
