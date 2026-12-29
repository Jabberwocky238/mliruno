use super::*;

/// `vfcmaddcsh`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfcmaddcsh_rrm",
    asmfmt = "vfcmaddcsh $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m32",
    mcfmt = "EVEX.128.F2.MAP6.W0(src2) 57 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfcmaddcshRrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
