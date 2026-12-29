use super::*;

/// `movhps`（寄存器、内存）
#[mlir::op(
    "x86.movhps_rm",
    asmfmt = "movhps $dst:xmm1, $addr:m64",
    mcfmt = "0F 16 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovhpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
