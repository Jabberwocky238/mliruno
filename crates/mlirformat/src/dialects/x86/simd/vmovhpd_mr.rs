use super::*;

/// `vmovhpd`（内存、寄存器）
#[mlir::op(
    "x86.vmovhpd_mr",
    asmfmt = "vmovhpd $addr:m64, $src1:xmm2 \
        | vmovhpd $addr:m64, $src1:xmm2",
    mcfmt = "VEX.128.66.0F.WIG 17 /r(src1, addr) \
        | EVEX.128.66.0F.W1 17 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovhpdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
