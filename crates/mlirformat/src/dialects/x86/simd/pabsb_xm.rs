use super::*;

/// `pabsb`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pabsb_xm",
    asmfmt = "pabsb $dst:mm1, $addr:m64",
    mcfmt = "0F 38 1C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PabsbXm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
