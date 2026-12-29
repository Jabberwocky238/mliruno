use super::*;

/// `vfpclasssh`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vfpclasssh_rri",
    asmfmt = "vfpclasssh $dst:k1 {k1}, $src1:xmm2, $imm:imm8",
    mcfmt = "EVEX.128.0F3A.W0 67 /r(dst, src1) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfpclassshRri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    #[dtype]
    pub dst: Kreg,
}
