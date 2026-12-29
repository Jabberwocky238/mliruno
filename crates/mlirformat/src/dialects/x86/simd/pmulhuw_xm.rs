use super::*;

/// `pmulhuw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pmulhuw_xm",
    asmfmt = "pmulhuw $dst:mm1, $addr:m64",
    mcfmt = "0F E4 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmulhuwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
