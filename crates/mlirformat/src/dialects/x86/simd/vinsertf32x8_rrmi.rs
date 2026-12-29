use super::*;

/// `vinsertf32x8`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vinsertf32x8_rrmi",
    asmfmt = "vinsertf32x8 $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m256, $imm:imm8",
    mcfmt = "EVEX.512.66.0F3A.W0(src1) 1A /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vinsertf32x8Rrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
