use super::*;

/// `pavgw`（寄存器、内存）
#[mlir::op(
    "x86.pavgw_rm",
    asmfmt = "pavgw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F E3 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PavgwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
