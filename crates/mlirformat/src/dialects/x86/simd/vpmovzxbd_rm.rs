use super::*;

/// `vpmovzxbd`（寄存器、内存）
#[mlir::op(
    "x86.vpmovzxbd_rm",
    asmfmt = "vpmovzxbd $dst:xmm1, $addr:m32 \
        | vpmovzxbd $dst:ymm1, $addr:m64 \
        | vpmovzxbd $dst:xmm1 {k1}{z}, $addr:m32 \
        | vpmovzxbd $dst:ymm1 {k1}{z}, $addr:m64 \
        | vpmovzxbd $dst:zmm1 {k1}{z}, $addr:m128",
    mcfmt = "VEX.128.66.0F38.WIG 31 /r(dst, addr) \
        | VEX.256.66.0F38.WIG 31 /r(dst, addr) \
        | EVEX.128.66.0F38.W0 31 /r(dst, addr) \
        | EVEX.256.66.0F38.W0 31 /r(dst, addr) \
        | EVEX.512.66.0F38.W0 31 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovzxbdRm {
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
