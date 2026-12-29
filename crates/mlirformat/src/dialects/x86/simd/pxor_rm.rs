use super::*;

/// `pxor`（寄存器、内存）
#[mlir::op(
    "x86.pxor_rm",
    asmfmt = "pxor $dst:xmm1, $addr:m128",
    mcfmt = "66 0F EF /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PxorRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
