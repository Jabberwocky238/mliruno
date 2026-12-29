use super::*;

/// `psllq`（寄存器、内存）
#[mlir::op(
    "x86.psllq_rm",
    asmfmt = "psllq $dst:xmm1, $addr:m128",
    mcfmt = "66 0F F3 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsllqRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
