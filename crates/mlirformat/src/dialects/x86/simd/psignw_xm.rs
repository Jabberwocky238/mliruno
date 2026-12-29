use super::*;

/// `psignw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psignw_xm",
    asmfmt = "psignw $dst:mm1, $addr:m64",
    mcfmt = "0F 38 09 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsignwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
