use super::*;

/// `vgetexppd`（寄存器、寄存器）
#[mlir::op(
    "x86.vgetexppd_rr",
    asmfmt = "vgetexppd $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vgetexppd $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vgetexppd $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.128.66.0F38.W1 42 /r(dst, src1) \
        | EVEX.256.66.0F38.W1 42 /r(dst, src1) \
        | EVEX.512.66.0F38.W1 42 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VgetexppdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
