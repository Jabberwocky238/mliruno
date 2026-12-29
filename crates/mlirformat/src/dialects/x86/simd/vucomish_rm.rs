use super::*;

/// `vucomish`（寄存器、内存）
#[mlir::op(
    "x86.vucomish_rm",
    asmfmt = "vucomish $src1:xmm1, $addr:m16",
    mcfmt = "EVEX.LIG.MAP5.W0 2E /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VucomishRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
