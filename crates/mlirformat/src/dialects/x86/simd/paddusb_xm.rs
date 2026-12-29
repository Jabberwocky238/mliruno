use super::*;

/// `paddusb`（MMX 寄存器、内存）
#[mlir::op(
    "x86.paddusb_xm",
    asmfmt = "paddusb $dst:mm1, $addr:m64",
    mcfmt = "0F DC /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PaddusbXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
