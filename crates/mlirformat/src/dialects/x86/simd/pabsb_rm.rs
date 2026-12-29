use super::*;

/// `pabsb`（寄存器、内存）
#[mlir::op(
    "x86.pabsb_rm",
    asmfmt = "pabsb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 1C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PabsbRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
