use super::*;

/// `vrndscaless`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vrndscaless_rrri",
    asmfmt = "vrndscaless $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3, $imm:imm8 {sae}",
    mcfmt = "EVEX.LIG.66.0F3A.W0(src1) 0A /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrndscalessRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub rc: Rc,
    #[dtype]
    pub dst: Vreg,
}
