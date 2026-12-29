use super::*;

/// `addsubps`（寄存器、内存）
#[mlir::op(
    "x86.addsubps_rm",
    asmfmt = "addsubps $dst:xmm1, $addr:m128",
    mcfmt = "F2 0F D0 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddsubpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
