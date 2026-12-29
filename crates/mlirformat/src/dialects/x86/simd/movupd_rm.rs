use super::*;

/// `movupd`（寄存器、内存）
#[mlir::op(
    "x86.movupd_rm",
    asmfmt = "movupd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 10 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovupdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
