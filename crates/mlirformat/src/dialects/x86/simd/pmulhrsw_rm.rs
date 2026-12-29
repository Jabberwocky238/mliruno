use super::*;

/// `pmulhrsw`（寄存器、内存）
#[mlir::op(
    "x86.pmulhrsw_rm",
    asmfmt = "pmulhrsw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 0B /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmulhrswRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
