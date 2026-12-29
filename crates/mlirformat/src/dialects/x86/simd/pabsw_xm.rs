use super::*;

/// `pabsw`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pabsw_xm",
    asmfmt = "pabsw $dst:mm1, $addr:m64",
    mcfmt = "0F 38 1D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PabswXm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
