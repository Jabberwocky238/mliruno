use super::*;

/// `vgetexpsh`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vgetexpsh_rrr",
    asmfmt = "vgetexpsh $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {sae}",
    mcfmt = "EVEX.128.66.MAP6.W0(src1) 43 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VgetexpshRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
