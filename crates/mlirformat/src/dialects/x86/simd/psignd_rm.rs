use super::*;

/// `psignd`（寄存器、内存）
#[mlir::op(
    "x86.psignd_rm",
    asmfmt = "psignd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 0A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsigndRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
