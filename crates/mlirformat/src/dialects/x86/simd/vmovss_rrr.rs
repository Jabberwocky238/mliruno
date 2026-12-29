use super::*;

/// `vmovss`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vmovss_rrr",
    asmfmt = "vmovss $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vmovss $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vmovss $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vmovss $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3",
    mcfmt = "VEX.LIG.F3.0F.WIG(src1) 10 /r(dst, src2) \
        | EVEX.LIG.F3.0F.W0(src1) 10 /r(dst, src2) \
        | VEX.LIG.F3.0F.WIG(src1) 11 /r(src2, dst) \
        | EVEX.LIG.F3.0F.W0(src1) 11 /r(src2, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovssRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
