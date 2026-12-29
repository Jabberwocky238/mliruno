use super::*;

/// `vcvtss2sd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtss2sd_rrr",
    asmfmt = "vcvtss2sd $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vcvtss2sd $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {sae}",
    mcfmt = "VEX.LIG.F3.0F.WIG(src1) 5A /r(dst, src2) \
        | EVEX.LIG.F3.0F.W0(src1) 5A /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtss2sdRrr {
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
