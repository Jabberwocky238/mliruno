use super::*;

/// `orps`（寄存器、内存）
#[mlir::op(
    "x86.orps_rm",
    asmfmt = "orps $dst:xmm1, $addr:m128",
    mcfmt = "0F 56 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct OrpsRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
