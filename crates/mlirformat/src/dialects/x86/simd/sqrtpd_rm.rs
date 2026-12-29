use super::*;

/// `sqrtpd`（寄存器、内存）
#[mlir::op(
    "x86.sqrtpd_rm",
    asmfmt = "sqrtpd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 51 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SqrtpdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
