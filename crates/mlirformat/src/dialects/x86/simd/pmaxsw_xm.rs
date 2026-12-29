use super::*;

/// `pmaxsw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pmaxsw_xm",
    asmfmt = "pmaxsw $dst:mm1, $addr:m64",
    mcfmt = "0F EE /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmaxswXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
