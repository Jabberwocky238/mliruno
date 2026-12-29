use super::*;

/// `pcmpeqd`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pcmpeqd_xm",
    asmfmt = "pcmpeqd $dst:mm1, $addr:m64",
    mcfmt = "0F 76 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpeqdXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
