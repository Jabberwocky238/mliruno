use super::*;

/// `movdqu`（寄存器、内存）
#[mlir::op(
    "x86.movdqu_rm",
    asmfmt = "movdqu $dst:xmm1, $addr:m128",
    mcfmt = "F3 0F 6F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovdquRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
