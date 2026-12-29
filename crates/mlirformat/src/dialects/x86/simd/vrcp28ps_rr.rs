use super::*;

/// `vrcp28ps`（寄存器、寄存器）
#[mlir::op(
    "x86.vrcp28ps_rr",
    asmfmt = "vrcp28ps $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.512.66.0F38.W0 CA /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrcp28psRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
