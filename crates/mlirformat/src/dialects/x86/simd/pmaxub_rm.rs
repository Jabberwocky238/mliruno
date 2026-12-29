use super::*;

/// `pmaxub`（寄存器、内存）
#[mlir::op(
    "x86.pmaxub_rm",
    asmfmt = "pmaxub $dst:xmm1, $addr:m128",
    mcfmt = "66 0F DE /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmaxubRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
