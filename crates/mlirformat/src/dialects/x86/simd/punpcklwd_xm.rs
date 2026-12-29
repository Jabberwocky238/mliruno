use super::*;

/// `punpcklwd`（MMX 寄存器、内存）
#[mlir::op(
    "x86.punpcklwd_xm",
    asmfmt = "punpcklwd $dst:mm1, $addr:m32",
    mcfmt = "0F 61 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpcklwdXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
