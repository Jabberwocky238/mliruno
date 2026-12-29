use super::*;

/// `pcmpgtd`（寄存器、内存）
#[mlir::op(
    "x86.pcmpgtd_rm",
    asmfmt = "pcmpgtd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 66 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpgtdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
