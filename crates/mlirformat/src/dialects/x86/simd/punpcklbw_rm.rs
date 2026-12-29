use super::*;

/// `punpcklbw`（寄存器、内存）
#[mlir::op(
    "x86.punpcklbw_rm",
    asmfmt = "punpcklbw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 60 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpcklbwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
