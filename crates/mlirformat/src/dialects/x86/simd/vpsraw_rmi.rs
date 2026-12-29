use super::*;

/// `vpsraw`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vpsraw_rmi",
    asmfmt = "vpsraw $dst:xmm1 {k1}{z}, $addr:m128, $imm:imm8 \
        | vpsraw $dst:ymm1 {k1}{z}, $addr:m256, $imm:imm8 \
        | vpsraw $dst:zmm1 {k1}{z}, $addr:m512, $imm:imm8",
    mcfmt = "EVEX.128.66.0F.W0(dst) 71 /4(addr) ib(imm) \
        | EVEX.256.66.0F.W0(dst) 71 /4(addr) ib(imm) \
        | EVEX.512.66.0F.W0(dst) 71 /4(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpsrawRmi {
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
