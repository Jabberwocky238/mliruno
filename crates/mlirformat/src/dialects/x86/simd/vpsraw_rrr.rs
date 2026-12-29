use super::*;

/// `vpsraw`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpsraw_rrr",
    asmfmt = "vpsraw $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpsraw $dst:ymm1, $src1:ymm2, $src2:xmm3 \
        | vpsraw $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vpsraw $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:xmm3 \
        | vpsraw $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:xmm3",
    mcfmt = "VEX.128.66.0F.WIG(src1) E1 /r(dst, src2) \
        | VEX.256.66.0F.WIG(src1) E1 /r(dst, src2) \
        | EVEX.128.66.0F.W0(src1) E1 /r(dst, src2) \
        | EVEX.256.66.0F.W0(src1) E1 /r(dst, src2) \
        | EVEX.512.66.0F.W0(src1) E1 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpsrawRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
