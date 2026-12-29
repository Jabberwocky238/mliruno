use super::*;

/// `vscalefsd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vscalefsd_rrm",
    asmfmt = "vscalefsd $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m64",
    mcfmt = "EVEX.LIG.66.0F38.W1(src1) 2D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VscalefsdRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
