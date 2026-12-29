use super::*;

/// `movlpd`（寄存器、内存）
#[mlir::op(
    "x86.movlpd_rm",
    asmfmt = "movlpd $dst:xmm1, $addr:m64",
    mcfmt = "66 0F 12 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovlpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
