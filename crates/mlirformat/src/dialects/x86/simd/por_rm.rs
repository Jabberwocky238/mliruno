use super::*;

/// `por`（寄存器、内存）
#[mlir::op(
    "x86.por_rm",
    asmfmt = "por $dst:xmm1, $addr:m128",
    mcfmt = "66 0F EB /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PorRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
