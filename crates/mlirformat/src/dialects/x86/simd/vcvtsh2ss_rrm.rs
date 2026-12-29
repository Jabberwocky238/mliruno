use super::*;

/// `vcvtsh2ss`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vcvtsh2ss_rrm",
    asmfmt = "vcvtsh2ss $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m16",
    mcfmt = "EVEX.LIG.MAP6.W0(src1) 13 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtsh2ssRrm {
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
