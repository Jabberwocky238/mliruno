use super::*;

/// `pcmpeqd`（寄存器、内存）
#[mlir::op(
    "x86.pcmpeqd_rm",
    asmfmt = "pcmpeqd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 76 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpeqdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
