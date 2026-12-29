use super::*;

/// `punpckhbw`（寄存器、内存）
#[mlir::op(
    "x86.punpckhbw_rm",
    asmfmt = "punpckhbw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 68 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpckhbwRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
