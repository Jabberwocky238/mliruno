use super::*;

/// `pmuludq`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pmuludq_xm",
    asmfmt = "pmuludq $dst:mm1, $addr:m64",
    mcfmt = "0F F4 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmuludqXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
