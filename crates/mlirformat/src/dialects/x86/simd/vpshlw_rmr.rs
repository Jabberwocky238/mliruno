use super::*;

/// `vpshlw`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.vpshlw_rmr",
    asmfmt = "vpshlw $dst:xmm1, $addr:m128, $src1:xmm3",
    mcfmt = "XOP.128.09.W0(src1) 95 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpshlwRmr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
