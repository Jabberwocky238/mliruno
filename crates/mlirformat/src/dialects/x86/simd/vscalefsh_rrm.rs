use super::*;

/// `vscalefsh`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vscalefsh_rrm",
    asmfmt = "vscalefsh $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m16",
    mcfmt = "EVEX.128.66.MAP6.W0(src1) 2D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VscalefshRrm {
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
