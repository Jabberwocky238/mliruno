use super::*;

/// `vpshlb`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.vpshlb_rmr",
    asmfmt = "vpshlb $dst:xmm1, $addr:m128, $src1:xmm3",
    mcfmt = "XOP.128.09.W0(src1) 94 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpshlbRmr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
