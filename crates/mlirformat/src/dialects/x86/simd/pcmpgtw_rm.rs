use super::*;

/// `pcmpgtw`（寄存器、内存）
#[mlir::op(
    "x86.pcmpgtw_rm",
    asmfmt = "pcmpgtw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 65 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpgtwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
