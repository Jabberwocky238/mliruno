use super::*;

/// `vpmovzxbw`（寄存器、内存）
#[mlir::op(
    "x86.vpmovzxbw_rm",
    asmfmt = "vpmovzxbw $dst:xmm1, $addr:m64 \
        | vpmovzxbw $dst:ymm1, $addr:m128 \
        | vpmovzxbw $dst:xmm1 {k1}{z}, $addr:m64 \
        | vpmovzxbw $dst:ymm1 {k1}{z}, $addr:m128 \
        | vpmovzxbw $dst:zmm1 {k1}{z}, $addr:m256",
    mcfmt = "VEX.128.66.0F38.WIG 30 /r(dst, addr) \
        | VEX.256.66.0F38.WIG 30 /r(dst, addr) \
        | EVEX.128.66.0F38.W0 30 /r(dst, addr) \
        | EVEX.256.66.0F38.W0 30 /r(dst, addr) \
        | EVEX.512.66.0F38.W0 30 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovzxbwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
