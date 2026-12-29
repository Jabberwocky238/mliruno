use super::*;

/// `psubusw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psubusw_xm",
    asmfmt = "psubusw $dst:mm1, $addr:m64",
    mcfmt = "0F D9 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubuswXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
