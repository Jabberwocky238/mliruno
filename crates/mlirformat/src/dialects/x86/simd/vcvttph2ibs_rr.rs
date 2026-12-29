use super::*;

/// `vcvttph2ibs`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttph2ibs_rr",
    asmfmt = "vcvttph2ibs $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttph2ibs $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvttph2ibs $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.128.MAP5.W0 68 /r(dst, src1) \
        | EVEX.256.MAP5.W0 68 /r(dst, src1) \
        | EVEX.512.MAP5.W0 68 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttph2ibsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
