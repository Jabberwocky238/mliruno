use super::*;

/// `psubq`（寄存器、内存）
#[mlir::op(
    "x86.psubq_rm",
    asmfmt = "psubq $dst:xmm1, $addr:m128",
    mcfmt = "66 0F FB /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubqRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
