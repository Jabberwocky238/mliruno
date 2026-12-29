use super::*;

/// `vfpclassbf16`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vfpclassbf16_rri",
    asmfmt = "vfpclassbf16 $dst:k1 {k1}, $src1:xmm2, $imm:imm8 \
        | vfpclassbf16 $dst:k1 {k1}, $src1:ymm2, $imm:imm8 \
        | vfpclassbf16 $dst:k1 {k1}, $src1:zmm2, $imm:imm8",
    mcfmt = "EVEX.128.F2.0F3A.W0 66 /r(dst, src1) ib(imm) \
        | EVEX.256.F2.0F3A.W0 66 /r(dst, src1) ib(imm) \
        | EVEX.512.F2.0F3A.W0 66 /r(dst, src1) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfpclassbf16Rri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
