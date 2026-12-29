use super::*;

/// `packuswb`（寄存器、内存）
#[mlir::op(
    "x86.packuswb_rm",
    asmfmt = "packuswb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 67 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PackuswbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
