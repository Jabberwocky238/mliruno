use super::*;

/// `vgetmantps`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vgetmantps_rmi",
    asmfmt = "vgetmantps $dst:xmm1 {k1}{z}, $addr:m128/m32bcst, $imm:imm8 \
        | vgetmantps $dst:ymm1 {k1}{z}, $addr:m256/m32bcst, $imm:imm8 \
        | vgetmantps $dst:zmm1 {k1}{z}, $addr:m512/m32bcst, $imm:imm8",
    mcfmt = "EVEX.128.66.0F3A.W0 26 /r(dst, addr) ib(imm) \
        | EVEX.256.66.0F3A.W0 26 /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F3A.W0 26 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VgetmantpsRmi {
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
