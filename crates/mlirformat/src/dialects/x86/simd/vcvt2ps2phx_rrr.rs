use super::*;

/// `vcvt2ps2phx`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvt2ps2phx_rrr",
    asmfmt = "vcvt2ps2phx $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vcvt2ps2phx $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vcvt2ps2phx $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3 {er}",
    mcfmt = "EVEX.128.66.0F38.W0(src1) 67 /r(dst, src2) \
        | EVEX.256.66.0F38.W0(src1) 67 /r(dst, src2) \
        | EVEX.512.66.0F38.W0(src1) 67 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvt2ps2phxRrr {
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
