use super::*;

/// `vcomxss`（寄存器、内存）
#[mlir::op(
    "x86.vcomxss_rm",
    asmfmt = "vcomxss $src1:xmm1, $addr:m32",
    mcfmt = "EVEX.LIG.F3.0F.W0 2F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcomxssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
