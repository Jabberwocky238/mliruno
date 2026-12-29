use super::*;

/// `psraw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psraw_xm",
    asmfmt = "psraw $dst:mm1, $addr:m64",
    mcfmt = "0F E1 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsrawXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
