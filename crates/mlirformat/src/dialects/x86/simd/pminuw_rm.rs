use super::*;

/// `pminuw`（寄存器、内存）
#[mlir::op(
    "x86.pminuw_rm",
    asmfmt = "pminuw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 3A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PminuwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
