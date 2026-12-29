use super::*;

/// `packusdw`（寄存器、内存）
#[mlir::op(
    "x86.packusdw_rm",
    asmfmt = "packusdw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 2B /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PackusdwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
