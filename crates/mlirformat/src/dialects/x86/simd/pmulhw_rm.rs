use super::*;

/// `pmulhw`（寄存器、内存）
#[mlir::op(
    "x86.pmulhw_rm",
    asmfmt = "pmulhw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F E5 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmulhwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
