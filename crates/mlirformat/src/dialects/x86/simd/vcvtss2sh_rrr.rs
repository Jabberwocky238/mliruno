use super::*;

/// `vcvtss2sh`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtss2sh_rrr",
    asmfmt = "vcvtss2sh $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {er}",
    mcfmt = "EVEX.LIG.MAP5.W0(src1) 1D /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtss2shRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
