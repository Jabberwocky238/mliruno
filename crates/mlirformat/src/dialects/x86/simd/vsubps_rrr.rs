use super::*;

/// `vsubps`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vsubps_rrr",
    asmfmt = "vsubps $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vsubps $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vsubps $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vsubps $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vsubps $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3 {er}",
    mcfmt = "VEX.128.0F.WIG(src1) 5C /r(dst, src2) \
        | VEX.256.0F.WIG(src1) 5C /r(dst, src2) \
        | EVEX.128.0F.W0(src1) 5C /r(dst, src2) \
        | EVEX.256.0F.W0(src1) 5C /r(dst, src2) \
        | EVEX.512.0F.W0(src1) 5C /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VsubpsRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
