use super::*;

/// `paddd`（MMX 寄存器、内存）
#[mlir::op(
    "x86.paddd_xm",
    asmfmt = "paddd $dst:mm1, $addr:m64",
    mcfmt = "0F FE /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PadddXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
