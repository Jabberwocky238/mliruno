use super::*;

/// `vminmaxps`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vminmaxps_rrri",
    asmfmt = "vminmaxps $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vminmaxps $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vminmaxps $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3, $imm:imm8 {sae}",
    mcfmt = "EVEX.128.66.0F3A.W0(src1) 52 /r(dst, src2) ib(imm) \
        | EVEX.256.66.0F3A.W0(src1) 52 /r(dst, src2) ib(imm) \
        | EVEX.512.66.0F3A.W0(src1) 52 /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VminmaxpsRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
