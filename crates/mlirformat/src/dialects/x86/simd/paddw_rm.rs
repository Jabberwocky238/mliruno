use super::*;

/// `paddw`（寄存器、内存）
#[mlir::op(
    "x86.paddw_rm",
    asmfmt = "paddw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F FD /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PaddwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
