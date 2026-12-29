use super::*;

/// `vptestnmw`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vptestnmw_rrm",
    asmfmt = "vptestnmw $dst:k1 {k1}, $src1:xmm2, $addr:m128 \
        | vptestnmw $dst:k1 {k1}, $src1:ymm2, $addr:m256 \
        | vptestnmw $dst:k1 {k1}, $src1:zmm2, $addr:m512",
    mcfmt = "EVEX.128.F3.0F38.W1(src1) 26 /r(dst, addr) \
        | EVEX.256.F3.0F38.W1(src1) 26 /r(dst, addr) \
        | EVEX.512.F3.0F38.W1(src1) 26 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VptestnmwRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
