use super::*;

/// `vrndscalebf16`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vrndscalebf16_rmi",
    asmfmt = "vrndscalebf16 $dst:xmm1 {k1}{z}, $addr:m128/m16bcst, $imm:imm8 \
        | vrndscalebf16 $dst:ymm1 {k1}{z}, $addr:m256/m16bcst, $imm:imm8 \
        | vrndscalebf16 $dst:zmm1 {k1}{z}, $addr:m512/m16bcst, $imm:imm8",
    mcfmt = "EVEX.128.F2.0F3A.W0 08 /r(dst, addr) ib(imm) \
        | EVEX.256.F2.0F3A.W0 08 /r(dst, addr) ib(imm) \
        | EVEX.512.F2.0F3A.W0 08 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrndscalebf16Rmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
