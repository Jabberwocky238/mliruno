use super::*;

/// `vpshufhw`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vpshufhw_rmi",
    asmfmt = "vpshufhw $dst:xmm1, $addr:m128, $imm:imm8 \
        | vpshufhw $dst:ymm1, $addr:m256, $imm:imm8 \
        | vpshufhw $dst:xmm1 {k1}{z}, $addr:m128, $imm:imm8 \
        | vpshufhw $dst:ymm1 {k1}{z}, $addr:m256, $imm:imm8 \
        | vpshufhw $dst:zmm1 {k1}{z}, $addr:m512, $imm:imm8",
    mcfmt = "VEX.128.F3.0F.WIG 70 /r(dst, addr) ib(imm) \
        | VEX.256.F3.0F.WIG 70 /r(dst, addr) ib(imm) \
        | EVEX.128.F3.0F.W0 70 /r(dst, addr) ib(imm) \
        | EVEX.256.F3.0F.W0 70 /r(dst, addr) ib(imm) \
        | EVEX.512.F3.0F.W0 70 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpshufhwRmi {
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
