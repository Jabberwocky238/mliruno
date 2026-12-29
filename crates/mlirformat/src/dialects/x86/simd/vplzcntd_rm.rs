use super::*;

/// `vplzcntd`（寄存器、内存）
#[mlir::op(
    "x86.vplzcntd_rm",
    asmfmt = "vplzcntd $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vplzcntd $dst:ymm1 {k1}{z}, $addr:m256/m32bcst \
        | vplzcntd $dst:zmm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.66.0F38.W0 44 /r(dst, addr) \
        | EVEX.256.66.0F38.W0 44 /r(dst, addr) \
        | EVEX.512.66.0F38.W0 44 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VplzcntdRm {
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
