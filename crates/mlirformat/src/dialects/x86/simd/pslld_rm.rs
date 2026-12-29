use super::*;

/// `pslld`（寄存器、内存）
#[mlir::op(
    "x86.pslld_rm",
    asmfmt = "pslld $dst:xmm1, $addr:m128",
    mcfmt = "66 0F F2 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PslldRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
