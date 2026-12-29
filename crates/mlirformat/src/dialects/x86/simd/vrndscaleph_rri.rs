use super::*;

/// `vrndscaleph`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vrndscaleph_rri",
    asmfmt = "vrndscaleph $dst:xmm1 {k1}{z}, $src1:xmm2, $imm:imm8 \
        | vrndscaleph $dst:ymm1 {k1}{z}, $src1:ymm2, $imm:imm8 \
        | vrndscaleph $dst:zmm1 {k1}{z}, $src1:zmm2, $imm:imm8 {sae}",
    mcfmt = "EVEX.128.0F3A.W0 08 /r(dst, src1) ib(imm) \
        | EVEX.256.0F3A.W0 08 /r(dst, src1) ib(imm) \
        | EVEX.512.0F3A.W0 08 /r(dst, src1) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrndscalephRri {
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
