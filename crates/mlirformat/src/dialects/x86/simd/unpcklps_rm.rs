use super::*;

/// `unpcklps`（寄存器、内存）
#[mlir::op(
    "x86.unpcklps_rm",
    asmfmt = "unpcklps $dst:xmm1, $addr:m128",
    mcfmt = "0F 14 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct UnpcklpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
