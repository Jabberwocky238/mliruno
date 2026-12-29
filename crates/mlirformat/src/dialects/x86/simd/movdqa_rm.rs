use super::*;

/// `movdqa`（寄存器、内存）
#[mlir::op(
    "x86.movdqa_rm",
    asmfmt = "movdqa $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 6F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovdqaRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
