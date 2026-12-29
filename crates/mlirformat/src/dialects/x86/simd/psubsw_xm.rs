use super::*;

/// `psubsw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psubsw_xm",
    asmfmt = "psubsw $dst:mm1, $addr:m64",
    mcfmt = "0F E9 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubswXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
