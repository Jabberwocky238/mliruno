use super::*;

/// `pmaddwd`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pmaddwd_xm",
    asmfmt = "pmaddwd $dst:mm1, $addr:m64",
    mcfmt = "0F F5 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmaddwdXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
