use super::*;

/// `vpmulhrsw`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpmulhrsw_rrm",
    asmfmt = "vpmulhrsw $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vpmulhrsw $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vpmulhrsw $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128 \
        | vpmulhrsw $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256 \
        | vpmulhrsw $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512",
    mcfmt = "VEX.128.66.0F38.WIG(src1) 0B /r(dst, addr) \
        | VEX.256.66.0F38.WIG(src1) 0B /r(dst, addr) \
        | EVEX.128.66.0F38.W0(src1) 0B /r(dst, addr) \
        | EVEX.256.66.0F38.W0(src1) 0B /r(dst, addr) \
        | EVEX.512.66.0F38.W0(src1) 0B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmulhrswRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
