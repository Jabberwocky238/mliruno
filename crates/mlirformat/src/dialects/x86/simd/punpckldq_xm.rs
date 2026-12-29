use super::*;

/// `punpckldq`（MMX 寄存器、内存）
#[mlir::op(
    "x86.punpckldq_xm",
    asmfmt = "punpckldq $dst:mm1, $addr:m32",
    mcfmt = "0F 62 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpckldqXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
