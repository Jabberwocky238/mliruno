use super::*;

/// `vp4dpwssds`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vp4dpwssds_rrm",
    asmfmt = "vp4dpwssds $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m128",
    mcfmt = "EVEX.512.F2.0F38.W0(src2) 53 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vp4dpwssdsRrm {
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
