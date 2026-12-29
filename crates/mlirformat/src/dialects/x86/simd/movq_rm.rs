use super::*;

/// `movq`（寄存器、内存）
#[mlir::op(
    "x86.movq_rm",
    asmfmt = "movq $dst:xmm1, $addr:m64",
    mcfmt = "F3 0F 7E /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
