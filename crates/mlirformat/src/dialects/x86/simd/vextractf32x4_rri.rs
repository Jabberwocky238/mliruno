use super::*;

/// `vextractf32x4`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vextractf32x4_rri",
    asmfmt = "vextractf32x4 $dst:xmm1 {k1}{z}, $src1:ymm2, $imm:imm8 \
        | vextractf32x4 $dst:xmm1 {k1}{z}, $src1:zmm2, $imm:imm8",
    mcfmt = "EVEX.256.66.0F3A.W0 19 /r(src1, dst) ib(imm) \
        | EVEX.512.66.0F3A.W0 19 /r(src1, dst) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vextractf32x4Rri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
