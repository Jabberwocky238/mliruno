use super::*;

/// `divpd`（寄存器、内存）
#[mlir::op(
    "x86.divpd_rm",
    asmfmt = "divpd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 5E /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct DivpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
