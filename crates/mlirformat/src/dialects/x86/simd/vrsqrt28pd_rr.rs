use super::*;

/// `vrsqrt28pd`（寄存器、寄存器）
#[mlir::op(
    "x86.vrsqrt28pd_rr",
    asmfmt = "vrsqrt28pd $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.512.66.0F38.W1 CC /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrsqrt28pdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
