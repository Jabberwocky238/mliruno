use super::*;

/// `paddq`（MMX 寄存器、内存）
#[mlir::op(
    "x86.paddq_xm",
    asmfmt = "paddq $dst:mm1, $addr:m64",
    mcfmt = "0F D4 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PaddqXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
