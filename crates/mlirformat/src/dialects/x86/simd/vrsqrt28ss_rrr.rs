use super::*;

/// `vrsqrt28ss`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vrsqrt28ss_rrr",
    asmfmt = "vrsqrt28ss $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {sae}",
    mcfmt = "EVEX.LIG.66.0F38.W0(src1) CD /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrsqrt28ssRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
