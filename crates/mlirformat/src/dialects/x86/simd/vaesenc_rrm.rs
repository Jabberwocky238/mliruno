use super::*;

/// `vaesenc`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vaesenc_rrm",
    asmfmt = "vaesenc $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vaesenc $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vaesenc $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vaesenc $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vaesenc $dst:zmm1, $src1:zmm2, $addr:m512",
    mcfmt = "VEX.128.66.0F38.WIG(src1) DC /r(dst, addr) \
        | VEX.256.66.0F38.WIG(src1) DC /r(dst, addr) \
        | EVEX.128.66.0F38.W0(src1) DC /r(dst, addr) \
        | EVEX.256.66.0F38.W0(src1) DC /r(dst, addr) \
        | EVEX.512.66.0F38.W0(src1) DC /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VaesencRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
