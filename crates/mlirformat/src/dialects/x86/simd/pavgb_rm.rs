use super::*;

/// `pavgb`（寄存器、内存）
#[mlir::op(
    "x86.pavgb_rm",
    asmfmt = "pavgb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F E0 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PavgbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
