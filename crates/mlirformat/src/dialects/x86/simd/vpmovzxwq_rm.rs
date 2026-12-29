use super::*;

/// `vpmovzxwq`（寄存器、内存）
#[mlir::op(
    "x86.vpmovzxwq_rm",
    asmfmt = "vpmovzxwq $dst:xmm1, $addr:m32 \
        | vpmovzxwq $dst:ymm1, $addr:m64 \
        | vpmovzxwq $dst:xmm1 {k1}{z}, $addr:m32 \
        | vpmovzxwq $dst:ymm1 {k1}{z}, $addr:m64 \
        | vpmovzxwq $dst:zmm1 {k1}{z}, $addr:m128",
    mcfmt = "VEX.128.66.0F38.WIG 34 /r(dst, addr) \
        | VEX.256.66.0F38.WIG 34 /r(dst, addr) \
        | EVEX.128.66.0F38.W0 34 /r(dst, addr) \
        | EVEX.256.66.0F38.W0 34 /r(dst, addr) \
        | EVEX.512.66.0F38.W0 34 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovzxwqRm {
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
