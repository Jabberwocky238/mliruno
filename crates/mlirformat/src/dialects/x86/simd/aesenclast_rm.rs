use super::*;

/// `aesenclast`（寄存器、内存）
#[mlir::op(
    "x86.aesenclast_rm",
    asmfmt = "aesenclast $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 DD /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AesenclastRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
