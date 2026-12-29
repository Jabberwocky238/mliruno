use super::*;

/// `psrad`（MMX 寄存器、内存）
#[mlir::op(
    "x86.psrad_xm",
    asmfmt = "psrad $dst:mm1, $addr:m64",
    mcfmt = "0F E2 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsradXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
