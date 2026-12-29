use super::*;

/// `vcvtsh2ss`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtsh2ss_rrr",
    asmfmt = "vcvtsh2ss $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {sae}",
    mcfmt = "EVEX.LIG.MAP6.W0(src1) 13 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtsh2ssRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
