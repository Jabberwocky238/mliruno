use super::*;

/// `pmaddwd`（寄存器、内存）
#[mlir::op(
    "x86.pmaddwd_rm",
    asmfmt = "pmaddwd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F F5 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmaddwdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
