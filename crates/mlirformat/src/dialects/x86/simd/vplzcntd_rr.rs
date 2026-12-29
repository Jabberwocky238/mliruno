use super::*;

/// `vplzcntd`（寄存器、寄存器）
#[mlir::op(
    "x86.vplzcntd_rr",
    asmfmt = "vplzcntd $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vplzcntd $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vplzcntd $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W0 44 /r(dst, src1) \
        | EVEX.256.66.0F38.W0 44 /r(dst, src1) \
        | EVEX.512.66.0F38.W0 44 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VplzcntdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
