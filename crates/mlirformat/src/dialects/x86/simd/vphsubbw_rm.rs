use super::*;

/// `vphsubbw`（寄存器、内存）
#[mlir::op(
    "x86.vphsubbw_rm",
    asmfmt = "vphsubbw $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 E1 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphsubbwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
