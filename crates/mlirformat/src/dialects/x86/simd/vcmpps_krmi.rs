use super::*;

/// `vcmpps`（掩码寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vcmpps_krmi",
    asmfmt = "vcmpps $dst:k1 {k1}, $src1:xmm2, $addr:m128/m32bcst, $imm:imm8 \
        | vcmpps $dst:k1 {k1}, $src1:ymm2, $addr:m256/m32bcst, $imm:imm8 \
        | vcmpps $dst:k1 {k1}, $src1:zmm2, $addr:m512/m32bcst, $imm:imm8",
    mcfmt = "EVEX.128.0F.W0(src1) C2 /r(dst, addr) ib(imm) \
        | EVEX.256.0F.W0(src1) C2 /r(dst, addr) ib(imm) \
        | EVEX.512.0F.W0(src1) C2 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcmppsKrmi {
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
