use super::*;

/// `vsubsh`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vsubsh_rrr",
    asmfmt = "vsubsh $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {er}",
    mcfmt = "EVEX.LIG.F3.MAP5.W0(src1) 5C /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VsubshRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
