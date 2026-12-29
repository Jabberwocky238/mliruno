use super::*;

/// `phaddsw`（寄存器、内存）
#[mlir::op(
    "x86.phaddsw_rm",
    asmfmt = "phaddsw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 03 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PhaddswRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
