use super::*;

/// `pmaxsb`（寄存器、内存）
#[mlir::op(
    "x86.pmaxsb_rm",
    asmfmt = "pmaxsb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 3C /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmaxsbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
