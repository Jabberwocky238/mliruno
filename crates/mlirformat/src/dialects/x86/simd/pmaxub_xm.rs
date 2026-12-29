use super::*;

/// `pmaxub`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pmaxub_xm",
    asmfmt = "pmaxub $dst:mm1, $addr:m64",
    mcfmt = "0F DE /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmaxubXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
