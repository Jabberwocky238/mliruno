use super::*;

/// `movddup`（寄存器、内存）
#[mlir::op(
    "x86.movddup_rm",
    asmfmt = "movddup $dst:xmm1, $addr:m64",
    mcfmt = "F2 0F 12 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovddupRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
