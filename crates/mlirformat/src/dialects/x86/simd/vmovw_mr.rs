use super::*;

/// `vmovw`（内存、寄存器）
#[mlir::op(
    "x86.vmovw_mr",
    asmfmt = "vmovw $addr:m16, $src1:xmm2",
    mcfmt = "EVEX.128.66.MAP5.W0 7E /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovwMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
