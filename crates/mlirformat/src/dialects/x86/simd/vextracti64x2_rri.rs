use super::*;

/// `vextracti64x2`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vextracti64x2_rri",
    asmfmt = "vextracti64x2 $dst:xmm1 {k1}{z}, $src1:ymm2, $imm:imm8 \
        | vextracti64x2 $dst:xmm1 {k1}{z}, $src1:zmm2, $imm:imm8",
    mcfmt = "EVEX.256.66.0F3A.W1 39 /r(src1, dst) ib(imm) \
        | EVEX.512.66.0F3A.W1 39 /r(src1, dst) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vextracti64x2Rri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
