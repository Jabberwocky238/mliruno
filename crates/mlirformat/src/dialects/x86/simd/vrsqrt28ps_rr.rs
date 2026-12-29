use super::*;

/// `vrsqrt28ps`（寄存器、寄存器）
#[mlir::op(
    "x86.vrsqrt28ps_rr",
    asmfmt = "vrsqrt28ps $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.512.66.0F38.W0 CC /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrsqrt28psRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
