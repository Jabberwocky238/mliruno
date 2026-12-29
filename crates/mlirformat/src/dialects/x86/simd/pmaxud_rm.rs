use super::*;

/// `pmaxud`（寄存器、内存）
#[mlir::op(
    "x86.pmaxud_rm",
    asmfmt = "pmaxud $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 3F /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmaxudRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
