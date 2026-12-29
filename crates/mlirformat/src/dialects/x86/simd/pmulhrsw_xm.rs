use super::*;

/// `pmulhrsw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pmulhrsw_xm",
    asmfmt = "pmulhrsw $dst:mm1, $addr:m64",
    mcfmt = "0F 38 0B /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmulhrswXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
