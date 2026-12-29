use super::*;

/// `movups`（寄存器、内存）
#[mlir::op(
    "x86.movups_rm",
    asmfmt = "movups $dst:xmm1, $addr:m128",
    mcfmt = "0F 10 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovupsRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
