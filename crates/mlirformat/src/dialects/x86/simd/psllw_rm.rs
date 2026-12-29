use super::*;

/// `psllw`（寄存器、内存）
#[mlir::op(
    "x86.psllw_rm",
    asmfmt = "psllw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F F1 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsllwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
