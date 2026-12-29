use super::*;

/// `phsubw`（寄存器、内存）
#[mlir::op(
    "x86.phsubw_rm",
    asmfmt = "phsubw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 05 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PhsubwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
