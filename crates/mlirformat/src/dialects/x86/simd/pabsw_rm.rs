use super::*;

/// `pabsw`（寄存器、内存）
#[mlir::op(
    "x86.pabsw_rm",
    asmfmt = "pabsw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 1D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PabswRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
