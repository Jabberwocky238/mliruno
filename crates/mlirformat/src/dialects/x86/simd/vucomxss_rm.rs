use super::*;

/// `vucomxss`（寄存器、内存）
#[mlir::op(
    "x86.vucomxss_rm",
    asmfmt = "vucomxss $src1:xmm1, $addr:m32",
    mcfmt = "EVEX.LIG.F3.0F.W0 2E /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VucomxssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
