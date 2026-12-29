use super::*;

/// `pminub`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pminub_xm",
    asmfmt = "pminub $dst:mm1, $addr:m64",
    mcfmt = "0F DA /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PminubXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
