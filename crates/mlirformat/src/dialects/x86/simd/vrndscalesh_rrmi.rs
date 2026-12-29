use super::*;

/// `vrndscalesh`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vrndscalesh_rrmi",
    asmfmt = "vrndscalesh $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m16, $imm:imm8",
    mcfmt = "EVEX.128.0F3A.W0(src1) 0A /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrndscaleshRrmi {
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
