use super::*;

/// `movlps`（寄存器、内存）
#[mlir::op(
    "x86.movlps_rm",
    asmfmt = "movlps $dst:xmm1, $addr:m64",
    mcfmt = "0F 12 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovlpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
