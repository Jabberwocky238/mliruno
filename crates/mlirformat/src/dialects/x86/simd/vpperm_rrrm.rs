use super::*;

/// `vpperm`（寄存器、寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpperm_rrrm",
    asmfmt = "vpperm $dst:xmm1, $src1:xmm2, $src2:xmm3, $addr:m128",
    mcfmt = "XOP.128.08.W1(src1) A3 /r(dst, addr) /is4(src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VppermRrrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
