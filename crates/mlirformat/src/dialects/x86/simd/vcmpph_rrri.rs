use super::*;

/// `vcmpph`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vcmpph_rrri",
    asmfmt = "vcmpph $dst:k1 {k1}, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vcmpph $dst:k1 {k1}, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vcmpph $dst:k1 {k1}, $src1:zmm2, $src2:zmm3, $imm:imm8 {sae}",
    mcfmt = "EVEX.128.0F3A.W0(src1) C2 /r(dst, src2) ib(imm) \
        | EVEX.256.0F3A.W0(src1) C2 /r(dst, src2) ib(imm) \
        | EVEX.512.0F3A.W0(src1) C2 /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcmpphRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
