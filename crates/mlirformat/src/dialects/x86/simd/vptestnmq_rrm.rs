use super::*;

/// `vptestnmq`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vptestnmq_rrm",
    asmfmt = "vptestnmq $dst:k1 {k1}, $src1:xmm2, $addr:m128/m64bcst \
        | vptestnmq $dst:k1 {k1}, $src1:ymm2, $addr:m256/m64bcst \
        | vptestnmq $dst:k1 {k1}, $src1:zmm2, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.F3.0F38.W1(src1) 27 /r(dst, addr) \
        | EVEX.256.F3.0F38.W1(src1) 27 /r(dst, addr) \
        | EVEX.512.F3.0F38.W1(src1) 27 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VptestnmqRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
