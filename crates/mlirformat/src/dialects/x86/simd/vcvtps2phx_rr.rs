use super::*;

/// `vcvtps2phx`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtps2phx_rr",
    asmfmt = "vcvtps2phx $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtps2phx $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vcvtps2phx $dst:ymm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "EVEX.128.66.MAP5.W0 1D /r(dst, src1) \
        | EVEX.256.66.MAP5.W0 1D /r(dst, src1) \
        | EVEX.512.66.MAP5.W0 1D /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2phxRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
