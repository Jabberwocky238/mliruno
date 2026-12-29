use super::*;

/// `unpcklpd`（寄存器、内存）
#[mlir::op(
    "x86.unpcklpd_rm",
    asmfmt = "unpcklpd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 14 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct UnpcklpdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
