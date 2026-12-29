use super::*;

/// `pminsw`（寄存器、内存）
#[mlir::op(
    "x86.pminsw_rm",
    asmfmt = "pminsw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F EA /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PminswRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
