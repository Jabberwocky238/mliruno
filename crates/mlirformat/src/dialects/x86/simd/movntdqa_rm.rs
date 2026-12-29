use super::*;

/// `movntdqa`（寄存器、内存）
#[mlir::op(
    "x86.movntdqa_rm",
    asmfmt = "movntdqa $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 2A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovntdqaRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
