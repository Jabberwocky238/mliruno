use super::*;

/// `vminmaxsd`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vminmaxsd_rrmi",
    asmfmt = "vminmaxsd $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m64, $imm:imm8",
    mcfmt = "EVEX.LIG.66.0F3A.W1(src1) 53 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VminmaxsdRrmi {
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
