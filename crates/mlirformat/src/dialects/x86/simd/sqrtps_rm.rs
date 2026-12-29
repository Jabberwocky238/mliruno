use super::*;

/// `sqrtps`（寄存器、内存）
#[mlir::op(
    "x86.sqrtps_rm",
    asmfmt = "sqrtps $dst:xmm1, $addr:m128",
    mcfmt = "0F 51 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SqrtpsRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
