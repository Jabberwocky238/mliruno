use super::*;

/// `paddsw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.paddsw_xm",
    asmfmt = "paddsw $dst:mm1, $addr:m64",
    mcfmt = "0F ED /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PaddswXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
