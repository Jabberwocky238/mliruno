use super::*;

/// `vfpclassph`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vfpclassph_rri",
    asmfmt = "vfpclassph $dst:k1 {k1}, $src1:xmm2, $imm:imm8 \
        | vfpclassph $dst:k1 {k1}, $src1:ymm2, $imm:imm8 \
        | vfpclassph $dst:k1 {k1}, $src1:zmm2, $imm:imm8",
    mcfmt = "EVEX.128.0F3A.W0 66 /r(dst, src1) ib(imm) \
        | EVEX.256.0F3A.W0 66 /r(dst, src1) ib(imm) \
        | EVEX.512.0F3A.W0 66 /r(dst, src1) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfpclassphRri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
