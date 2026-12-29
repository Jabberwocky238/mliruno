use super::*;

/// `vfmulcsh`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfmulcsh_rrm",
    asmfmt = "vfmulcsh $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m32",
    mcfmt = "EVEX.LIG.F3.MAP6.W0(src1) D7 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfmulcshRrm {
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
