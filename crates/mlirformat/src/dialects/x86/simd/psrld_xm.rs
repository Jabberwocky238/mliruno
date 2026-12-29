use super::*;

/// `psrld`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psrld_xm",
    asmfmt = "psrld $dst:mm1, $addr:m64",
    mcfmt = "0F D2 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsrldXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
