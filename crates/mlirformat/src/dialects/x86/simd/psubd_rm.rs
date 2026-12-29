use super::*;

/// `psubd`（寄存器、内存）
#[mlir::op(
    "x86.psubd_rm",
    asmfmt = "psubd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F FA /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
