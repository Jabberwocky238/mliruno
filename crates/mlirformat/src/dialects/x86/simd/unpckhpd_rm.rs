use super::*;

/// `unpckhpd`（寄存器、内存）
#[mlir::op(
    "x86.unpckhpd_rm",
    asmfmt = "unpckhpd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 15 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct UnpckhpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
