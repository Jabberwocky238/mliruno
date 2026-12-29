use super::*;

/// `paddsb`（MMX 寄存器、内存）
#[mlir::op(
    "x86.paddsb_xm",
    asmfmt = "paddsb $dst:mm1, $addr:m64",
    mcfmt = "0F EC /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PaddsbXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
