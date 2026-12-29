use super::*;

/// `movq`（MMX 寄存器、内存）
#[mlir::op(
    "x86.movq_xm",
    asmfmt = "movq $dst:mm1, $addr:m64",
    mcfmt = "0F 6F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovqXm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
