use super::*;

/// `vpopcntq`（寄存器、内存）
#[mlir::op(
    "x86.vpopcntq_rm",
    asmfmt = "vpopcntq $dst:xmm1 {k1}{z}, $addr:m128/m64bcst \
        | vpopcntq $dst:ymm1 {k1}{z}, $addr:m256/m64bcst \
        | vpopcntq $dst:zmm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.66.0F38.W1 55 /r(dst, addr) \
        | EVEX.256.66.0F38.W1 55 /r(dst, addr) \
        | EVEX.512.66.0F38.W1 55 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpopcntqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
