use super::*;

/// `vextractf32x4`（内存、寄存器、立即数）
#[mlir::op(
    "x86.vextractf32x4_mri",
    asmfmt = "vextractf32x4 $addr:m128 {k1}, $src1:ymm2, $imm:imm8 \
        | vextractf32x4 $addr:m128 {k1}, $src1:zmm2, $imm:imm8",
    mcfmt = "EVEX.256.66.0F3A.W0 19 /r(src1, addr) ib(imm) \
        | EVEX.512.66.0F3A.W0 19 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vextractf32x4Mri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
}
