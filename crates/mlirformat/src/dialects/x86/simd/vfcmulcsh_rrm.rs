use super::*;

/// `vfcmulcsh`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfcmulcsh_rrm",
    asmfmt = "vfcmulcsh $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m32",
    mcfmt = "EVEX.LIG.F2.MAP6.W0(src1) D7 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfcmulcshRrm {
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
