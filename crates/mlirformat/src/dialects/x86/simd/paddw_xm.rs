use super::*;

/// `paddw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.paddw_xm",
    asmfmt = "paddw $dst:mm1, $addr:m64",
    mcfmt = "0F FD /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PaddwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
