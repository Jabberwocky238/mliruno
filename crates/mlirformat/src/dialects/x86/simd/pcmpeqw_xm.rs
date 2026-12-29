use super::*;

/// `pcmpeqw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pcmpeqw_xm",
    asmfmt = "pcmpeqw $dst:mm1, $addr:m64",
    mcfmt = "0F 75 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpeqwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
