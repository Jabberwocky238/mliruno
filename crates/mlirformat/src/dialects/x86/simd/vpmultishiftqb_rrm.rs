use super::*;

/// `vpmultishiftqb`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpmultishiftqb_rrm",
    asmfmt = "vpmultishiftqb $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m64bcst \
        | vpmultishiftqb $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m64bcst \
        | vpmultishiftqb $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.66.0F38.W1(src1) 83 /r(dst, addr) \
        | EVEX.256.66.0F38.W1(src1) 83 /r(dst, addr) \
        | EVEX.512.66.0F38.W1(src1) 83 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmultishiftqbRrm {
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
