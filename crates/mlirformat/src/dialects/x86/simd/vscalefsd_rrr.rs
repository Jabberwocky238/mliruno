use super::*;

/// `vscalefsd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vscalefsd_rrr",
    asmfmt = "vscalefsd $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {er}",
    mcfmt = "EVEX.LIG.66.0F38.W1(src1) 2D /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VscalefsdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
