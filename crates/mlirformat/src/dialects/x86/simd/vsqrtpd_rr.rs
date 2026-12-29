use super::*;

/// `vsqrtpd`（寄存器、寄存器）
#[mlir::op(
    "x86.vsqrtpd_rr",
    asmfmt = "vsqrtpd $dst:xmm1, $src1:xmm2 \
        | vsqrtpd $dst:ymm1, $src1:ymm2 \
        | vsqrtpd $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vsqrtpd $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vsqrtpd $dst:zmm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "VEX.128.66.0F.WIG 51 /r(dst, src1) \
        | VEX.256.66.0F.WIG 51 /r(dst, src1) \
        | EVEX.128.66.0F.W1 51 /r(dst, src1) \
        | EVEX.256.66.0F.W1 51 /r(dst, src1) \
        | EVEX.512.66.0F.W1 51 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VsqrtpdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
