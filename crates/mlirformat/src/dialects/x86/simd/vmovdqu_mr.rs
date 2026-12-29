use super::*;

/// `vmovdqu`（内存、寄存器）
#[mlir::op(
    "x86.vmovdqu_mr",
    asmfmt = "vmovdqu $addr:m128, $src1:xmm2 \
        | vmovdqu $addr:m256, $src1:ymm2",
    mcfmt = "VEX.128.F3.0F.WIG 7F /r(src1, addr) \
        | VEX.256.F3.0F.WIG 7F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovdquMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
