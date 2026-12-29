use super::*;

/// `movss`（寄存器、内存）
#[mlir::op(
    "x86.movss_rm",
    asmfmt = "movss $dst:xmm1, $addr:m32",
    mcfmt = "F3 0F 10 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovssRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
