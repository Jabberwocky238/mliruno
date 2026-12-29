use super::*;

/// `pcmpeqw`（寄存器、内存）
#[mlir::op(
    "x86.pcmpeqw_rm",
    asmfmt = "pcmpeqw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 75 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpeqwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
