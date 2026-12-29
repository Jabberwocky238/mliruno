use super::*;

/// `movhpd`（寄存器、内存）
#[mlir::op(
    "x86.movhpd_rm",
    asmfmt = "movhpd $dst:xmm1, $addr:m64",
    mcfmt = "66 0F 16 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovhpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
