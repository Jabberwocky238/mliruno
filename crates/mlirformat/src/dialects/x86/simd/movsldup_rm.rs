use super::*;

/// `movsldup`（寄存器、内存）
#[mlir::op(
    "x86.movsldup_rm",
    asmfmt = "movsldup $dst:xmm1, $addr:m128",
    mcfmt = "F3 0F 12 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovsldupRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
