use super::*;

/// `pand`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pand_xm",
    asmfmt = "pand $dst:mm1, $addr:m64",
    mcfmt = "0F DB /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PandXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
