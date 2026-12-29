use super::*;

/// `vcomxsd`（寄存器、内存）
#[mlir::op(
    "x86.vcomxsd_rm",
    asmfmt = "vcomxsd $src1:xmm1, $addr:m64",
    mcfmt = "EVEX.LIG.F2.0F.W1 2F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcomxsdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
