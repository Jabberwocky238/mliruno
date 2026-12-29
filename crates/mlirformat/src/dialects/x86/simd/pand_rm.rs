use super::*;

/// `pand`（寄存器、内存）
#[mlir::op(
    "x86.pand_rm",
    asmfmt = "pand $dst:xmm1, $addr:m128",
    mcfmt = "66 0F DB /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PandRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
