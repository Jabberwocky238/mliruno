use super::*;

/// `punpcklwd`（寄存器、内存）
#[mlir::op(
    "x86.punpcklwd_rm",
    asmfmt = "punpcklwd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 61 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PunpcklwdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
