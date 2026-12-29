use super::*;

/// `vrsqrt28sd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vrsqrt28sd_rrr",
    asmfmt = "vrsqrt28sd $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {sae}",
    mcfmt = "EVEX.LIG.66.0F38.W1(src1) CD /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrsqrt28sdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
