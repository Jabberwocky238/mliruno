use super::*;

/// `vrcp28pd`（寄存器、寄存器）
#[mlir::op(
    "x86.vrcp28pd_rr",
    asmfmt = "vrcp28pd $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.512.66.0F38.W1 CA /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrcp28pdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
