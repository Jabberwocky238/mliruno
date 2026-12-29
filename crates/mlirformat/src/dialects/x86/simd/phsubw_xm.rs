use super::*;

/// `phsubw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.phsubw_xm",
    asmfmt = "phsubw $dst:mm1, $addr:m64",
    mcfmt = "0F 38 05 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PhsubwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
