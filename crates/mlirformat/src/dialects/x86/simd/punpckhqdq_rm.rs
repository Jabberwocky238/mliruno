use super::*;

/// `punpckhqdq`（寄存器、内存）
#[mlir::op(
    "x86.punpckhqdq_rm",
    asmfmt = "punpckhqdq $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 6D /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpckhqdqRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
