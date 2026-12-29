use super::*;

/// `psubsb`（寄存器、内存）
#[mlir::op(
    "x86.psubsb_rm",
    asmfmt = "psubsb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F E8 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PsubsbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
