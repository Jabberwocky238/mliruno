use super::*;

/// `psubusb`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psubusb_xm",
    asmfmt = "psubusb $dst:mm1, $addr:m64",
    mcfmt = "0F D8 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubusbXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
