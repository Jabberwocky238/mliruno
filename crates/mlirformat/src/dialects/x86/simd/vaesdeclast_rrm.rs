use super::*;

/// `vaesdeclast`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vaesdeclast_rrm",
    asmfmt = "vaesdeclast $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vaesdeclast $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vaesdeclast $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vaesdeclast $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vaesdeclast $dst:zmm1, $src1:zmm2, $addr:m512",
    mcfmt = "VEX.128.66.0F38.WIG(src1) DF /r(dst, addr) \
        | VEX.256.66.0F38.WIG(src1) DF /r(dst, addr) \
        | EVEX.128.66.0F38.W0(src1) DF /r(dst, addr) \
        | EVEX.256.66.0F38.W0(src1) DF /r(dst, addr) \
        | EVEX.512.66.0F38.W0(src1) DF /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VaesdeclastRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
