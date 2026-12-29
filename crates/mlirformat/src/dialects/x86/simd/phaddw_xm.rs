use super::*;

/// `phaddw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.phaddw_xm",
    asmfmt = "phaddw $dst:mm1, $addr:m64",
    mcfmt = "0F 38 01 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PhaddwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
