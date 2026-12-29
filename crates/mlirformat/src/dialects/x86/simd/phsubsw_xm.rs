use super::*;

/// `phsubsw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.phsubsw_xm",
    asmfmt = "phsubsw $dst:mm1, $addr:m64",
    mcfmt = "0F 38 07 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PhsubswXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
