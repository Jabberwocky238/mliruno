use super::*;

/// `punpckhdq`（MMX 寄存器、内存）
#[mlir::op(
    "x86.punpckhdq_xm",
    asmfmt = "punpckhdq $dst:mm1, $addr:m64",
    mcfmt = "0F 6A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpckhdqXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
