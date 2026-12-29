use super::*;

/// `paddsb`（寄存器、内存）
#[mlir::op(
    "x86.paddsb_rm",
    asmfmt = "paddsb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F EC /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PaddsbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
