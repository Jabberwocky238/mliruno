use super::*;

/// `pandn`（寄存器、内存）
#[mlir::op(
    "x86.pandn_rm",
    asmfmt = "pandn $dst:xmm1, $addr:m128",
    mcfmt = "66 0F DF /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PandnRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
