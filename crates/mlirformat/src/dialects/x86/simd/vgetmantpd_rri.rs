use super::*;

/// `vgetmantpd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vgetmantpd_rri",
    asmfmt = "vgetmantpd $dst:xmm1 {k1}{z}, $src1:xmm2, $imm:imm8 \
        | vgetmantpd $dst:ymm1 {k1}{z}, $src1:ymm2, $imm:imm8 \
        | vgetmantpd $dst:zmm1 {k1}{z}, $src1:zmm2, $imm:imm8 {sae}",
    mcfmt = "EVEX.128.66.0F3A.W1 26 /r(dst, src1) ib(imm) \
        | EVEX.256.66.0F3A.W1 26 /r(dst, src1) ib(imm) \
        | EVEX.512.66.0F3A.W1 26 /r(dst, src1) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VgetmantpdRri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
