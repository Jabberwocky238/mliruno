use super::*;

/// `psraw`（寄存器、内存）
#[mlir::op(
    "x86.psraw_rm",
    asmfmt = "psraw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F E1 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsrawRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
