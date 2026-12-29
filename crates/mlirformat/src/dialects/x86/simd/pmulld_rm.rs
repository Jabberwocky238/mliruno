use super::*;

/// `pmulld`（寄存器、内存）
#[mlir::op(
    "x86.pmulld_rm",
    asmfmt = "pmulld $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 40 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmulldRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
