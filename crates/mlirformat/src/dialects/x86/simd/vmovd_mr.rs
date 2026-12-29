use super::*;

/// `vmovd`（内存、寄存器）
#[mlir::op(
    "x86.vmovd_mr",
    asmfmt = "vmovd $addr:m32, $src1:xmm2 \
        | vmovd $addr:m32, $src1:xmm2",
    mcfmt = "VEX.128.66.0F.W0 7E /r(src1, addr) \
        | EVEX.128.66.0F.W0 7E /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
