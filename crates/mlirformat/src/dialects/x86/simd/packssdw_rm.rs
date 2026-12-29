use super::*;

/// `packssdw`（寄存器、内存）
#[mlir::op(
    "x86.packssdw_rm",
    asmfmt = "packssdw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 6B /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PackssdwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
