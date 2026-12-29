use super::*;

/// `vfnmsub231sh`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfnmsub231sh_rrm",
    asmfmt = "vfnmsub231sh $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m16",
    mcfmt = "EVEX.LIG.66.MAP6.W0(src2) BF /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfnmsub231shRrm {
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
