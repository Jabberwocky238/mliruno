use super::*;

/// `hsubps`（寄存器、内存）
#[mlir::op(
    "x86.hsubps_rm",
    asmfmt = "hsubps $dst:xmm1, $addr:m128",
    mcfmt = "F2 0F 7D /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct HsubpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
