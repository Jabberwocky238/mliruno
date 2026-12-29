use super::*;

/// `maxps`（寄存器、内存）
#[mlir::op(
    "x86.maxps_rm",
    asmfmt = "maxps $dst:xmm1, $addr:m128",
    mcfmt = "0F 5F /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MaxpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
