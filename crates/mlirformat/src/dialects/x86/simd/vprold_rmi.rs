use super::*;

/// `vprold`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vprold_rmi",
    asmfmt = "vprold $dst:xmm1 {k1}{z}, $addr:m128/m32bcst, $imm:imm8 \
        | vprold $dst:ymm1 {k1}{z}, $addr:m256/m32bcst, $imm:imm8 \
        | vprold $dst:zmm1 {k1}{z}, $addr:m512/m32bcst, $imm:imm8",
    mcfmt = "EVEX.128.66.0F.W0(dst) 72 /1(addr) ib(imm) \
        | EVEX.256.66.0F.W0(dst) 72 /1(addr) ib(imm) \
        | EVEX.512.66.0F.W0(dst) 72 /1(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VproldRmi {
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
