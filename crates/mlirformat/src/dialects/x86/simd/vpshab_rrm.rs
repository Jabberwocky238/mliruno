use super::*;

/// `vpshab`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpshab_rrm",
    asmfmt = "vpshab $dst:xmm1, $src1:xmm2, $addr:m128",
    mcfmt = "XOP.128.09.W1(src1) 98 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpshabRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
