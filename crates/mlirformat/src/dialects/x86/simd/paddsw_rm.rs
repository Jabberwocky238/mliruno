use super::*;

/// `paddsw`（寄存器、内存）
#[mlir::op(
    "x86.paddsw_rm",
    asmfmt = "paddsw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F ED /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PaddswRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
