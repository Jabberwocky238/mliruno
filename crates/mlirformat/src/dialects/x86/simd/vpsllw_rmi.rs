use super::*;

/// `vpsllw`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vpsllw_rmi",
    asmfmt = "vpsllw $dst:xmm1 {k1}{z}, $addr:m128, $imm:imm8 \
        | vpsllw $dst:ymm1 {k1}{z}, $addr:m256, $imm:imm8 \
        | vpsllw $dst:zmm1 {k1}{z}, $addr:m512, $imm:imm8",
    mcfmt = "EVEX.128.66.0F.W0(dst) 71 /6(addr) ib(imm) \
        | EVEX.256.66.0F.W0(dst) 71 /6(addr) ib(imm) \
        | EVEX.512.66.0F.W0(dst) 71 /6(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpsllwRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
