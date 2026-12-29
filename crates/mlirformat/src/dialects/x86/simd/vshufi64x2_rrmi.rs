use super::*;

/// `vshufi64x2`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vshufi64x2_rrmi",
    asmfmt = "vshufi64x2 $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m64bcst, $imm:imm8 \
        | vshufi64x2 $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m64bcst, $imm:imm8",
    mcfmt = "EVEX.256.66.0F3A.W1(src1) 43 /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F3A.W1(src1) 43 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vshufi64x2Rrmi {
    pub src1: ValueId,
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
