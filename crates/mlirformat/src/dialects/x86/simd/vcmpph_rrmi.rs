use super::*;

/// `vcmpph`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vcmpph_rrmi",
    asmfmt = "vcmpph $dst:k1 {k1}, $src1:xmm2, $addr:m128/m16bcst, $imm:imm8 \
        | vcmpph $dst:k1 {k1}, $src1:ymm2, $addr:m256/m16bcst, $imm:imm8 \
        | vcmpph $dst:k1 {k1}, $src1:zmm2, $addr:m512/m16bcst, $imm:imm8",
    mcfmt = "EVEX.128.0F3A.W0(src1) C2 /r(dst, addr) ib(imm) \
        | EVEX.256.0F3A.W0(src1) C2 /r(dst, addr) ib(imm) \
        | EVEX.512.0F3A.W0(src1) C2 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcmpphRrmi {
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
