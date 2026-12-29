use super::*;

/// `psignb`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psignb_xm",
    asmfmt = "psignb $dst:mm1, $addr:m64",
    mcfmt = "0F 38 08 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsignbXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
