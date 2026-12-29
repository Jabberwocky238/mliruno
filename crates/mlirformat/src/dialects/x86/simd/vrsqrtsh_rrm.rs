use super::*;

/// `vrsqrtsh`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vrsqrtsh_rrm",
    asmfmt = "vrsqrtsh $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m16",
    mcfmt = "EVEX.LIG.66.MAP6.W0(src1) 4F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrsqrtshRrm {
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
