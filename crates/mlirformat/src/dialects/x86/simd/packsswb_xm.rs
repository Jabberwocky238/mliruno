use super::*;

/// `packsswb`（MMX 寄存器、内存）
#[mlir::op(
    "x86.packsswb_xm",
    asmfmt = "packsswb $dst:mm1, $addr:m64",
    mcfmt = "0F 63 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PacksswbXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
