use super::*;

/// `vucomxsh`（寄存器、内存）
#[mlir::op(
    "x86.vucomxsh_rm",
    asmfmt = "vucomxsh $src1:xmm1, $addr:m16",
    mcfmt = "EVEX.128.F3.MAP5.W0 2E /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VucomxshRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
