use super::*;

/// `vminmaxsd`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vminmaxsd_rrri",
    asmfmt = "vminmaxsd $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3, $imm:imm8 {sae}",
    mcfmt = "EVEX.LIG.66.0F3A.W1(src1) 53 /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VminmaxsdRrri {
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
