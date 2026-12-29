use super::*;

/// `psubd`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psubd_xm",
    asmfmt = "psubd $dst:mm1, $addr:m64",
    mcfmt = "0F FA /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubdXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
