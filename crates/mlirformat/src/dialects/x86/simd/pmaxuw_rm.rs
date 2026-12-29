use super::*;

/// `pmaxuw`（寄存器、内存）
#[mlir::op(
    "x86.pmaxuw_rm",
    asmfmt = "pmaxuw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 3E /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmaxuwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
