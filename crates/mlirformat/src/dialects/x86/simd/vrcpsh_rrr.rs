use super::*;

/// `vrcpsh`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vrcpsh_rrr",
    asmfmt = "vrcpsh $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3",
    mcfmt = "EVEX.LIG.66.MAP6.W0(src1) 4D /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrcpshRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
