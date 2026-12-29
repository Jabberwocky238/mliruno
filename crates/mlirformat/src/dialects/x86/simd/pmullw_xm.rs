use super::*;

/// `pmullw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pmullw_xm",
    asmfmt = "pmullw $dst:mm1, $addr:m64",
    mcfmt = "0F D5 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmullwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
