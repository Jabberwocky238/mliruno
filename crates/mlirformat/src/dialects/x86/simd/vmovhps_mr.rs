use super::*;

/// `vmovhps`（内存、寄存器）
#[mlir::op(
    "x86.vmovhps_mr",
    asmfmt = "vmovhps $addr:m64, $src1:xmm2 \
        | vmovhps $addr:m64, $src1:xmm2",
    mcfmt = "VEX.128.0F.WIG 17 /r(src1, addr) \
        | EVEX.128.0F.W0 17 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovhpsMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
