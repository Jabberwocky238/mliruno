use super::*;

/// `vmovlps`（内存、寄存器）
#[mlir::op(
    "x86.vmovlps_mr",
    asmfmt = "vmovlps $addr:m64, $src1:xmm2 \
        | vmovlps $addr:m64, $src1:xmm2",
    mcfmt = "VEX.128.0F.WIG 13 /r(src1, addr) \
        | EVEX.128.0F.W0 13 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovlpsMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
