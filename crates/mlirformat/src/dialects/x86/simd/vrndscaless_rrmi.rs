use super::*;

/// `vrndscaless`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vrndscaless_rrmi",
    asmfmt = "vrndscaless $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m32, $imm:imm8",
    mcfmt = "EVEX.LIG.66.0F3A.W0(src1) 0A /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrndscalessRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
