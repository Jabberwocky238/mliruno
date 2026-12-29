use super::*;

/// `pmulhw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pmulhw_xm",
    asmfmt = "pmulhw $dst:mm1, $addr:m64",
    mcfmt = "0F E5 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmulhwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
