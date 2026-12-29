use super::*;

/// `vprotq`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vprotq_rrm",
    asmfmt = "vprotq $dst:xmm1, $src1:xmm2, $addr:m128",
    mcfmt = "XOP.128.09.W1(src1) 93 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VprotqRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
