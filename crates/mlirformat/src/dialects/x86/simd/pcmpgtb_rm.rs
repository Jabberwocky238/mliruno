use super::*;

/// `pcmpgtb`（寄存器、内存）
#[mlir::op(
    "x86.pcmpgtb_rm",
    asmfmt = "pcmpgtb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 64 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpgtbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
