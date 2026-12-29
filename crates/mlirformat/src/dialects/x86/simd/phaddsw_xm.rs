use super::*;

/// `phaddsw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.phaddsw_xm",
    asmfmt = "phaddsw $dst:mm1, $addr:m64",
    mcfmt = "0F 38 03 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PhaddswXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
