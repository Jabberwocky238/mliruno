use super::*;

/// `vmovsh`（内存、寄存器）
#[mlir::op(
    "x86.vmovsh_mr",
    asmfmt = "vmovsh $addr:m16 {k1}, $src1:xmm2",
    mcfmt = "EVEX.LIG.F3.MAP5.W0 11 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovshMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
}
