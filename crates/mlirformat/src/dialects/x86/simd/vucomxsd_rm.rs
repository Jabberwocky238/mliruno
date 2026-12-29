use super::*;

/// `vucomxsd`（寄存器、内存）
#[mlir::op(
    "x86.vucomxsd_rm",
    asmfmt = "vucomxsd $src1:xmm1, $addr:m64",
    mcfmt = "EVEX.LIG.F2.0F.W1 2E /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VucomxsdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
