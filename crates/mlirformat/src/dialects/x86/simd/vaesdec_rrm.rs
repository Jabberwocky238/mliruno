use super::*;

/// `vaesdec`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vaesdec_rrm",
    asmfmt = "vaesdec $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vaesdec $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vaesdec $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vaesdec $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vaesdec $dst:zmm1, $src1:zmm2, $addr:m512",
    mcfmt = "VEX.128.66.0F38.WIG(src1) DE /r(dst, addr) \
        | VEX.256.66.0F38.WIG(src1) DE /r(dst, addr) \
        | EVEX.128.66.0F38.W0(src1) DE /r(dst, addr) \
        | EVEX.256.66.0F38.W0(src1) DE /r(dst, addr) \
        | EVEX.512.66.0F38.W0(src1) DE /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VaesdecRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
