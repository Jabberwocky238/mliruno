use super::*;

/// `psubb`（寄存器、内存）
#[mlir::op(
    "x86.psubb_rm",
    asmfmt = "psubb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F F8 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
