use super::*;

/// `vpopcntd`（寄存器、内存）
#[mlir::op(
    "x86.vpopcntd_rm",
    asmfmt = "vpopcntd $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vpopcntd $dst:ymm1 {k1}{z}, $addr:m256/m32bcst \
        | vpopcntd $dst:zmm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.66.0F38.W0 55 /r(dst, addr) \
        | EVEX.256.66.0F38.W0 55 /r(dst, addr) \
        | EVEX.512.66.0F38.W0 55 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpopcntdRm {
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
