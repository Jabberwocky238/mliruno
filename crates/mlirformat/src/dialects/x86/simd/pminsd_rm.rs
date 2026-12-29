use super::*;

/// `pminsd`（寄存器、内存）
#[mlir::op(
    "x86.pminsd_rm",
    asmfmt = "pminsd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 39 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PminsdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
