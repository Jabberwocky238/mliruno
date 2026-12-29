use super::*;

/// `packssdw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.packssdw_xm",
    asmfmt = "packssdw $dst:mm1, $addr:m64",
    mcfmt = "0F 6B /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PackssdwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
