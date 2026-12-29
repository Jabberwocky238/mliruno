use super::*;

/// `sqrtss`（寄存器、内存）
#[mlir::op(
    "x86.sqrtss_rm",
    asmfmt = "sqrtss $dst:xmm1, $addr:m32",
    mcfmt = "F3 0F 51 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SqrtssRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
