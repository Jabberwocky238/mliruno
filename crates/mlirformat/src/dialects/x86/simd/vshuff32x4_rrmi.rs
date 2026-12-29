use super::*;

/// `vshuff32x4`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vshuff32x4_rrmi",
    asmfmt = "vshuff32x4 $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m32bcst, $imm:imm8 \
        | vshuff32x4 $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m32bcst, $imm:imm8",
    mcfmt = "EVEX.256.66.0F3A.W0(src1) 23 /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F3A.W0(src1) 23 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vshuff32x4Rrmi {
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
