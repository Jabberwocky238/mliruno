use super::*;

/// `vprotd`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.vprotd_rmr",
    asmfmt = "vprotd $dst:xmm1, $addr:m128, $src1:xmm3",
    mcfmt = "XOP.128.09.W0(src1) 92 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VprotdRmr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
