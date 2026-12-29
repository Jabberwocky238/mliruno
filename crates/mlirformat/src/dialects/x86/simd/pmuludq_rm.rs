use super::*;

/// `pmuludq`（寄存器、内存）
#[mlir::op(
    "x86.pmuludq_rm",
    asmfmt = "pmuludq $dst:xmm1, $addr:m128",
    mcfmt = "66 0F F4 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmuludqRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
