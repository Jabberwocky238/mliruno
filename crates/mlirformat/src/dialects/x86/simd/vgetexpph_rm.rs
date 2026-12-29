use super::*;

/// `vgetexpph`（寄存器、内存）
#[mlir::op(
    "x86.vgetexpph_rm",
    asmfmt = "vgetexpph $dst:xmm1 {k1}{z}, $addr:m128/m16bcst \
        | vgetexpph $dst:ymm1 {k1}{z}, $addr:m256/m16bcst \
        | vgetexpph $dst:zmm1 {k1}{z}, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.66.MAP6.W0 42 /r(dst, addr) \
        | EVEX.256.66.MAP6.W0 42 /r(dst, addr) \
        | EVEX.512.66.MAP6.W0 42 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VgetexpphRm {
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
