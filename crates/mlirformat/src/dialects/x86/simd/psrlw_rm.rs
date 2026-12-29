use super::*;

/// `psrlw`（寄存器、内存）
#[mlir::op(
    "x86.psrlw_rm",
    asmfmt = "psrlw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F D1 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsrlwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
