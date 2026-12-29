use super::*;

/// `vsqrtbf16`（寄存器、内存）
#[mlir::op(
    "x86.vsqrtbf16_rm",
    asmfmt = "vsqrtbf16 $dst:xmm1 {k1}{z}, $addr:m128/m16bcst \
        | vsqrtbf16 $dst:ymm1 {k1}{z}, $addr:m256/m16bcst \
        | vsqrtbf16 $dst:zmm1 {k1}{z}, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.66.MAP5.W0 51 /r(dst, addr) \
        | EVEX.256.66.MAP5.W0 51 /r(dst, addr) \
        | EVEX.512.66.MAP5.W0 51 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vsqrtbf16Rm {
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
