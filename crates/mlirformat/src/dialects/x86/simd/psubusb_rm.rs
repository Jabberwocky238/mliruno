use super::*;

/// `psubusb`（寄存器、内存）
#[mlir::op(
    "x86.psubusb_rm",
    asmfmt = "psubusb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F D8 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubusbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
