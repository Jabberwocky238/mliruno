use super::*;

/// `vreduceph`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vreduceph_rmi",
    asmfmt = "vreduceph $dst:xmm1 {k1}{z}, $addr:m128/m16bcst, $imm:imm8 \
        | vreduceph $dst:ymm1 {k1}{z}, $addr:m256/m16bcst, $imm:imm8 \
        | vreduceph $dst:zmm1 {k1}{z}, $addr:m512/m16bcst, $imm:imm8",
    mcfmt = "EVEX.128.0F3A.W0 56 /r(dst, addr) ib(imm) \
        | EVEX.256.0F3A.W0 56 /r(dst, addr) ib(imm) \
        | EVEX.512.0F3A.W0 56 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VreducephRmi {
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
