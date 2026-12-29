use super::*;

/// `andpd`（寄存器、内存）
#[mlir::op(
    "x86.andpd_rm",
    asmfmt = "andpd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 54 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
