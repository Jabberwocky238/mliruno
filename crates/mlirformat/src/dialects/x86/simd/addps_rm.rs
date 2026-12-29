use super::*;

/// `addps`（寄存器、内存）
#[mlir::op(
    "x86.addps_rm",
    asmfmt = "addps $dst:xmm1, $addr:m128",
    mcfmt = "0F 58 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
