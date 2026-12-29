use super::*;

/// `vcvtsd2sh`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtsd2sh_rrr",
    asmfmt = "vcvtsd2sh $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {er}",
    mcfmt = "EVEX.LIG.F2.MAP5.W1(src1) 5A /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtsd2shRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
