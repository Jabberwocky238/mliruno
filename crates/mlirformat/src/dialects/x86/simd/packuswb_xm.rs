use super::*;

/// `packuswb`（MMX 寄存器、内存）
#[mlir::op(
    "x86.packuswb_xm",
    asmfmt = "packuswb $dst:mm1, $addr:m64",
    mcfmt = "0F 67 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PackuswbXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
