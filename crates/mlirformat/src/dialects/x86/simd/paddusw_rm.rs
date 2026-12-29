use super::*;

/// `paddusw`（寄存器、内存）
#[mlir::op(
    "x86.paddusw_rm",
    asmfmt = "paddusw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F DD /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PadduswRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
