use super::*;

/// `movsd`（寄存器、内存）
#[mlir::op(
    "x86.movsd_rm",
    asmfmt = "movsd $dst:xmm1, $addr:m64",
    mcfmt = "F2 0F 10 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovsdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
