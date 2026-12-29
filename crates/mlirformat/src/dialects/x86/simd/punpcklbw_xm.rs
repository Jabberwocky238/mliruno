use super::*;

/// `punpcklbw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.punpcklbw_xm",
    asmfmt = "punpcklbw $dst:mm1, $addr:m32",
    mcfmt = "0F 60 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpcklbwXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
