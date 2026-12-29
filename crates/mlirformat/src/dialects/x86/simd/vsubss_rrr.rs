use super::*;

/// `vsubss`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vsubss_rrr",
    asmfmt = "vsubss $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vsubss $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {er}",
    mcfmt = "VEX.LIG.F3.0F.WIG(src1) 5C /r(dst, src2) \
        | EVEX.LIG.F3.0F.W0(src1) 5C /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VsubssRrr {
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
