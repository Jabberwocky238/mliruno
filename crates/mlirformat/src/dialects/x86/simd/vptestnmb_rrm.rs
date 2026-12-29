use super::*;

/// `vptestnmb`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vptestnmb_rrm",
    asmfmt = "vptestnmb $dst:k1 {k1}, $src1:xmm2, $addr:m128 \
        | vptestnmb $dst:k1 {k1}, $src1:ymm2, $addr:m256 \
        | vptestnmb $dst:k1 {k1}, $src1:zmm2, $addr:m512",
    mcfmt = "EVEX.128.F3.0F38.W0(src1) 26 /r(dst, addr) \
        | EVEX.256.F3.0F38.W0(src1) 26 /r(dst, addr) \
        | EVEX.512.F3.0F38.W0(src1) 26 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VptestnmbRrm {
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
