use super::*;

/// `movshdup`（寄存器、内存）
#[mlir::op(
    "x86.movshdup_rm",
    asmfmt = "movshdup $dst:xmm1, $addr:m128",
    mcfmt = "F3 0F 16 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovshdupRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
