use super::*;

/// `vfpclassss`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vfpclassss_rri",
    asmfmt = "vfpclassss $dst:k1 {k1}, $src1:xmm2, $imm:imm8",
    mcfmt = "EVEX.LIG.66.0F3A.W0 67 /r(dst, src1) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfpclassssRri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    #[dtype]
    pub dst: Kreg,
}
