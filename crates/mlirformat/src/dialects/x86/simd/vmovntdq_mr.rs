use super::*;

/// `vmovntdq`（内存、寄存器）
#[mlir::op(
    "x86.vmovntdq_mr",
    asmfmt = "vmovntdq $addr:m128, $src1:xmm2 \
        | vmovntdq $addr:m256, $src1:ymm2 \
        | vmovntdq $addr:m128, $src1:xmm2 \
        | vmovntdq $addr:m256, $src1:ymm2 \
        | vmovntdq $addr:m512, $src1:zmm2",
    mcfmt = "VEX.128.66.0F.WIG E7 /r(src1, addr) \
        | VEX.256.66.0F.WIG E7 /r(src1, addr) \
        | EVEX.128.66.0F.W0 E7 /r(src1, addr) \
        | EVEX.256.66.0F.W0 E7 /r(src1, addr) \
        | EVEX.512.66.0F.W0 E7 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovntdqMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
