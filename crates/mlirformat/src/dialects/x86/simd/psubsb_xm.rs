use super::*;

/// `psubsb`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psubsb_xm",
    asmfmt = "psubsb $dst:mm1, $addr:m64",
    mcfmt = "0F E8 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubsbXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
