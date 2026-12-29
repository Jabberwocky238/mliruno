use super::*;

/// `vcmpbf16`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vcmpbf16_rrmi",
    asmfmt = "vcmpbf16 $dst:k1 {k1}, $src1:xmm2, $addr:m128/m16bcst, $imm:imm8 \
        | vcmpbf16 $dst:k1 {k1}, $src1:ymm2, $addr:m256/m16bcst, $imm:imm8 \
        | vcmpbf16 $dst:k1 {k1}, $src1:zmm2, $addr:m512/m16bcst, $imm:imm8",
    mcfmt = "EVEX.128.F2.0F3A.W0(src1) C2 /r(dst, addr) ib(imm) \
        | EVEX.256.F2.0F3A.W0(src1) C2 /r(dst, addr) ib(imm) \
        | EVEX.512.F2.0F3A.W0(src1) C2 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcmpbf16Rrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
