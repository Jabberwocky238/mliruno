use super::*;

/// `vmovdqa`（内存、寄存器）
#[mlir::op(
    "x86.vmovdqa_mr",
    asmfmt = "vmovdqa $addr:m128, $src1:xmm2 \
        | vmovdqa $addr:m256, $src1:ymm2",
    mcfmt = "VEX.128.66.0F.WIG 7F /r(src1, addr) \
        | VEX.256.66.0F.WIG 7F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovdqaMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
