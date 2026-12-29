use super::*;

/// `vsubpd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vsubpd_rrr",
    asmfmt = "vsubpd $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vsubpd $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vsubpd $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vsubpd $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vsubpd $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3 {er}",
    mcfmt = "VEX.128.66.0F.WIG(src1) 5C /r(dst, src2) \
        | VEX.256.66.0F.WIG(src1) 5C /r(dst, src2) \
        | EVEX.128.66.0F.W1(src1) 5C /r(dst, src2) \
        | EVEX.256.66.0F.W1(src1) 5C /r(dst, src2) \
        | EVEX.512.66.0F.W1(src1) 5C /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VsubpdRrr {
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
