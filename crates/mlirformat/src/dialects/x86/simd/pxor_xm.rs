use super::*;

/// `pxor`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pxor_xm",
    asmfmt = "pxor $dst:mm1, $addr:m64",
    mcfmt = "0F EF /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PxorXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
