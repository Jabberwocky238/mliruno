use super::*;

/// `vexp2pd`（寄存器、寄存器）
#[mlir::op(
    "x86.vexp2pd_rr",
    asmfmt = "vexp2pd $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.512.66.0F38.W1 C8 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vexp2pdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
