use super::*;

/// `subps`（寄存器、内存）
#[mlir::op(
    "x86.subps_rm",
    asmfmt = "subps $dst:xmm1, $addr:m128",
    mcfmt = "0F 5C /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SubpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
