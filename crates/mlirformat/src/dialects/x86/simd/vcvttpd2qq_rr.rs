use super::*;

/// `vcvttpd2qq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttpd2qq_rr",
    asmfmt = "vcvttpd2qq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttpd2qq $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvttpd2qq $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.128.66.0F.W1 7A /r(dst, src1) \
        | EVEX.256.66.0F.W1 7A /r(dst, src1) \
        | EVEX.512.66.0F.W1 7A /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttpd2qqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
