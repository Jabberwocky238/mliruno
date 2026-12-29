use super::*;

/// `psubq`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psubq_xm",
    asmfmt = "psubq $dst:mm1, $addr:m64",
    mcfmt = "0F FB /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubqXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
