use super::*;

/// `pavgw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pavgw_xm",
    asmfmt = "pavgw $dst:mm1, $addr:m64",
    mcfmt = "0F E3 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PavgwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
