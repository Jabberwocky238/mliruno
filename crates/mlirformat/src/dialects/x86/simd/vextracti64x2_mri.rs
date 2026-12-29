use super::*;

/// `vextracti64x2`（内存、寄存器、立即数）
#[mlir::op(
    "x86.vextracti64x2_mri",
    asmfmt = "vextracti64x2 $addr:m128 {k1}, $src1:ymm2, $imm:imm8 \
        | vextracti64x2 $addr:m128 {k1}, $src1:zmm2, $imm:imm8",
    mcfmt = "EVEX.256.66.0F3A.W1 39 /r(src1, addr) ib(imm) \
        | EVEX.512.66.0F3A.W1 39 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vextracti64x2Mri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
}
