use super::*;

/// `vsqrtps`（寄存器、寄存器）
#[mlir::op(
    "x86.vsqrtps_rr",
    asmfmt = "vsqrtps $dst:xmm1, $src1:xmm2 \
        | vsqrtps $dst:ymm1, $src1:ymm2 \
        | vsqrtps $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vsqrtps $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vsqrtps $dst:zmm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "VEX.128.0F.WIG 51 /r(dst, src1) \
        | VEX.256.0F.WIG 51 /r(dst, src1) \
        | EVEX.128.0F.W0 51 /r(dst, src1) \
        | EVEX.256.0F.W0 51 /r(dst, src1) \
        | EVEX.512.0F.W0 51 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VsqrtpsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
