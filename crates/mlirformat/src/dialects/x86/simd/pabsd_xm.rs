use super::*;

/// `pabsd`（MMX 寄存器、内存）
#[mlir::op(
    "x86.pabsd_xm",
    asmfmt = "pabsd $dst:mm1, $addr:m64",
    mcfmt = "0F 38 1E /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PabsdXm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
