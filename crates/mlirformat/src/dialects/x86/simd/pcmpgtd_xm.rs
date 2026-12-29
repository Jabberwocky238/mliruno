use super::*;

/// `pcmpgtd`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pcmpgtd_xm",
    asmfmt = "pcmpgtd $dst:mm1, $addr:m64",
    mcfmt = "0F 66 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpgtdXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
