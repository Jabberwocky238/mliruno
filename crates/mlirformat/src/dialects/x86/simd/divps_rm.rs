use super::*;

/// `divps`（寄存器、内存）
#[mlir::op(
    "x86.divps_rm",
    asmfmt = "divps $dst:xmm1, $addr:m128",
    mcfmt = "0F 5E /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct DivpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
