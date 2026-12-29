use super::*;

/// `ptest`（寄存器、内存）
#[mlir::op(
    "x86.ptest_rm",
    asmfmt = "ptest $src1:xmm1, $addr:m128",
    mcfmt = "66 0F 38 17 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PtestRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
