use super::*;

/// `pcmpeqb`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pcmpeqb_xm",
    asmfmt = "pcmpeqb $dst:mm1, $addr:m64",
    mcfmt = "0F 74 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpeqbXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
