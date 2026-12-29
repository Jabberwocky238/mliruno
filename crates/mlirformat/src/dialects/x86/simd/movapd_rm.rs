use super::*;

/// `movapd`（寄存器、内存）
#[mlir::op(
    "x86.movapd_rm",
    asmfmt = "movapd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 28 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovapdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
