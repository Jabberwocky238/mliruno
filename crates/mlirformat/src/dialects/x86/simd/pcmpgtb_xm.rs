use super::*;

/// `pcmpgtb`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pcmpgtb_xm",
    asmfmt = "pcmpgtb $dst:mm1, $addr:m64",
    mcfmt = "0F 64 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpgtbXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
