use super::*;

/// `punpcklqdq`（寄存器、内存）
#[mlir::op(
    "x86.punpcklqdq_rm",
    asmfmt = "punpcklqdq $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 6C /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpcklqdqRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
