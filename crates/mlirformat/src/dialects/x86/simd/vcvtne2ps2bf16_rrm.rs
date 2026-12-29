use super::*;

/// `vcvtne2ps2bf16`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vcvtne2ps2bf16_rrm",
    asmfmt = "vcvtne2ps2bf16 $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m32bcst \
        | vcvtne2ps2bf16 $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m32bcst \
        | vcvtne2ps2bf16 $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.F2.0F38.W0(src1) 72 /r(dst, addr) \
        | EVEX.256.F2.0F38.W0(src1) 72 /r(dst, addr) \
        | EVEX.512.F2.0F38.W0(src1) 72 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtne2ps2bf16Rrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
