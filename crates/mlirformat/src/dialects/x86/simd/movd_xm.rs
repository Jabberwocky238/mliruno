use super::*;

/// `movd`（MMX 寄存器、内存）
#[mlir::op(
    "x86.movd_xm",
    asmfmt = "movd $dst:mm1, $addr:m32",
    mcfmt = "0F 6E /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovdXm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
