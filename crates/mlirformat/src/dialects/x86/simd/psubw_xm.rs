use super::*;

/// `psubw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psubw_xm",
    asmfmt = "psubw $dst:mm1, $addr:m64",
    mcfmt = "0F F9 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
