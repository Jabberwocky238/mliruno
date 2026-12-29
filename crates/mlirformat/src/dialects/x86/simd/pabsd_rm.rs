use super::*;

/// `pabsd`（寄存器、内存）
#[mlir::op(
    "x86.pabsd_rm",
    asmfmt = "pabsd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 1E /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PabsdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
