use super::*;

/// `movaps`（寄存器、内存）
#[mlir::op(
    "x86.movaps_rm",
    asmfmt = "movaps $dst:xmm1, $addr:m128",
    mcfmt = "0F 28 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovapsRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
